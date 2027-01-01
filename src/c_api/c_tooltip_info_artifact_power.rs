//! WM108 §A: `GetArtifactPowerByID` selects one artifact-power rank row and
//! composes the name, rank row, spacer and spell text.
//!
//! Retail/PTR/Forever `TooltipInfoDocumentation.lua:53` declare the getter.
//! Publication on PTR and Forever is **INFERRED** shared-model reuse.
//!
//! Modelled from WM108 §A and WM94 §5:
//! - the power record supplies `ArtifactID`, `MaxPurchasableRank`, `Flags` and
//!   `Tier`; the selected rank is the stored rank, a stored zero selects rank 1,
//!   and `Flags & 0x40` forces rank 1;
//! - the rank record (`RankIndex == selected - 1`) supplies the spell ID, and a
//!   missing power or rank record is a miss;
//! - the rank row is emitted only when neither `0x40` nor `0x4` is set; it shows
//!   the stored rank and the displayed maximum, and a nonzero bonus selects
//!   `INCREASE_STAT_COLOR` instead of `HIGHLIGHT_FONT_COLOR`;
//! - the displayed maximum is `MaxPurchasableRank`, plus the artifact tier minus
//!   the power tier when `0x20` is set, and 255 when `0x8` is set; a nonzero
//!   bonus is reduced by one before the colour test when `0x10` is set;
//! - the spacer before the spell text exists only when the rank row is shown.
//!
//! EMULATED seams, each named:
//! - the footer gate: the pinned export has no `Artifact` table, so the simulator
//!   cannot resolve an artifact object to `ArtifactCategoryID == 2`. WM108 §A2
//!   makes the footer-suppression query true in that case, so every footer row —
//!   cost, learn, end-game unlinked and unlinked — is skipped. Affordability,
//!   `ArtifactCanLearn` and `ArtifactOtherLinked` therefore stay unreached rather
//!   than invented.
//! - the "local player-state bit" that selects the raw maximum instead of the
//!   capped maximum is not identified in the evidence, so the capped maximum is
//!   published.
//! - the published `data.type` is not recorded by WM94/WM108. The simulator
//!   publishes 1 (`Enum.TooltipDataType.Spell`) because the composition is a name
//!   plus spell text; replace it when native evidence lands.
//! - the rank row's native line type is UNKNOWN; the producer starts it as
//!   plain, then the shared builder applies its modeled named-color remap.

use crate::c_api::tooltip_getter_args::signed;
use crate::c_api::tooltip_power_catalog_data::{ARTIFACT_POWER_RANKS, ARTIFACT_POWERS};
use crate::lua_api::globals::missing_surface::tooltip_info::{
    append_line, compose_tooltip, format_global_pair, named_color,
};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use sim_items::c_api::c_tooltip_info_artifact_power::BLANK_TEXT;
use sim_items::c_api::c_tooltip_info_artifact_power::FLAG_END_GAME_UNLINKED;
use sim_items::c_api::c_tooltip_info_artifact_power::FLAG_RANK_ONE;
use sim_items::c_api::c_tooltip_info_artifact_power::LINE_TYPE_BLANK;
use sim_items::c_api::c_tooltip_info_artifact_power::LINE_TYPE_PLAIN;
use sim_items::c_api::c_tooltip_info_artifact_power::LINE_TYPE_SPELL_DESCRIPTION;
use sim_items::c_api::c_tooltip_info_artifact_power::LINE_TYPE_SPELL_NAME;
use sim_items::c_api::c_tooltip_info_artifact_power::PowerRecord;
use sim_items::c_api::c_tooltip_info_artifact_power::TOOLTIP_TYPE_ARTIFACT_POWER;
use sim_items::c_api::c_tooltip_info_artifact_power::USAGE;
use sim_items::c_api::c_tooltip_info_artifact_power::displayed_maximum;
use sim_items::c_api::c_tooltip_info_artifact_power::rank_row_color;
use sim_items::c_api::c_tooltip_info_artifact_power::selected_rank;
use sim_items::c_api::c_tooltip_info_artifact_power::stored_power;

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetArtifactPowerByID",
        get_artifact_power_by_id,
    )
}

fn get_artifact_power_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let power_id = signed(state, 1, USAGE)?;
    let Some(power) = power_record(power_id) else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    let stored = stored_power(state, power_id)?;
    let selected_rank = selected_rank(power.flags, stored.current_rank);
    let Some(spell_id) = rank_spell(power_id, selected_rank) else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    let tooltip = compose_tooltip(state, TOOLTIP_TYPE_ARTIFACT_POWER, None);
    if let Some(name) = crate::spell_lookup::get_spell_name(spell_id) {
        append_line(state, tooltip, LINE_TYPE_SPELL_NAME, name, None);
    }
    let hides_rank_row = power.flags & (FLAG_RANK_ONE | FLAG_END_GAME_UNLINKED) != 0;
    if !hides_rank_row {
        let maximum = displayed_maximum(state, &power)?;
        let text = format_global_pair(
            state,
            "TOOLTIP_TALENT_RANK",
            f64::from(stored.current_rank),
            maximum as f64,
        )?;
        let colour = rank_row_color(state, power.flags, stored.bonus_ranks);
        append_line(state, tooltip, LINE_TYPE_PLAIN, &text, colour);
        append_line(state, tooltip, LINE_TYPE_BLANK, BLANK_TEXT, None);
    }
    append_rank_description(state, tooltip, spell_id)?;
    state.push(tooltip);
    Ok(1)
}

// R88h280: missing spell data does not suppress the rank or spacer.
fn append_rank_description(
    state: &mut LuaState,
    tooltip: rilua::Val,
    spell_id: u32,
) -> LuaResult<()> {
    if !crate::spell_lookup::spell_exists(spell_id) {
        return Ok(());
    }
    let description = {
        let sim = borrow_state(state)?;
        crate::spell_description_resolver::resolve_spell_description(&sim, spell_id)
    };
    if !description.is_empty() {
        let green = named_color(state, "GREEN_FONT_COLOR");
        append_line(
            state,
            tooltip,
            LINE_TYPE_SPELL_DESCRIPTION,
            &description,
            green,
        );
    }
    Ok(())
}

fn power_record(power_id: i32) -> Option<PowerRecord> {
    let power_id = u32::try_from(power_id).ok()?;
    let index = ARTIFACT_POWERS
        .binary_search_by_key(&power_id, |&(id, _, _, _, _)| id)
        .ok()?;
    let (_, _artifact_id, max_purchasable_rank, flags, tier) = ARTIFACT_POWERS[index];
    Some(PowerRecord {
        max_purchasable_rank,
        flags,
        tier,
    })
}

fn rank_spell(power_id: i32, rank: i32) -> Option<u32> {
    let power_id = u32::try_from(power_id).ok()?;
    let rank_index = u8::try_from(rank.checked_sub(1)?).ok()?;
    let key = (power_id, rank_index);
    ARTIFACT_POWER_RANKS
        .binary_search_by_key(&key, |&(id, index, _)| (id, index))
        .ok()
        .map(|index| ARTIFACT_POWER_RANKS[index].2)
}
