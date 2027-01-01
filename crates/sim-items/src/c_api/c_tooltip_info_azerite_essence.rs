//! R88n.2 Retail `C_TooltipInfo` Azerite Essence getters.

use crate::c_api::azerite_essence_spell_selector::{
    AzeriteEssenceSpellSelector, spell_for_selector,
};
use crate::c_api::tooltip_azerite_catalog_data::{
    AZERITE_ESSENCE_POWERS, AZERITE_ESSENCES, AzeriteEssenceCatalogRecord,
    AzeriteEssencePowerRecord,
};
use crate::lua_api::globals::missing_surface::tooltip_info::append_line;
use crate::lua_api::methods::{
    borrow_state, call_function_state, create_string, table_set, val_to_string,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub const ESSENCE_USAGE: &str =
    "Usage: local data = C_TooltipInfo.GetAzeriteEssence(essenceID [, rank])";
pub const ESSENCE_SLOT_USAGE: &str =
    "Usage: local data = C_TooltipInfo.GetAzeriteEssenceSlot(slot)";
pub const MAX_ESSENCE_SLOT: u8 = 3;
pub const SOURCE_STAGE_DISABLED_NEXT_RANK: u32 = 4;
pub const TOOLTIP_TYPE_AZERITE_ESSENCE: f64 = 8.0;
// Simulator policy for name and heading rows; their native line type is UNKNOWN.
pub const LINE_TYPE_ESSENCE_TEXT: f64 = 0.0;
const LINE_TYPE_SOURCE_DESCRIPTION: f64 = 0.0;
pub const LINE_TYPE_POWER_DESCRIPTION: f64 = 5.0;

pub fn format_essence_heading(state: &mut LuaState, name: &str, rank: u32) -> LuaResult<String> {
    let template = crate::c_api::global_val(state, "AZERITE_ESSENCE_TOOLTIP_NAME_RANK");
    let formatter = crate::c_api::global_val(state, "format");
    let name = create_string(state, name);
    let text = call_function_state(
        state,
        formatter,
        &[template, name, Val::Num(f64::from(rank))],
    )?;
    val_to_string(state, text).ok_or_else(|| {
        rilua::runtime_error("localized Azerite Essence name/rank formatting returned no text")
    })
}

pub fn essence_record(essence_id: i32) -> Option<&'static AzeriteEssenceCatalogRecord> {
    let essence_id = u32::try_from(essence_id).ok()?;
    let index = AZERITE_ESSENCES
        .binary_search_by_key(&essence_id, |record| record.id)
        .ok()?;
    AZERITE_ESSENCES.get(index)
}

pub fn power_record(essence_id: i32, rank: u32) -> Option<&'static AzeriteEssencePowerRecord> {
    let essence_id = u32::try_from(essence_id).ok()?;
    let key = (essence_id, rank);
    let index = AZERITE_ESSENCE_POWERS
        .binary_search_by_key(&key, |record| (record.essence_id, record.rank))
        .ok()?;
    AZERITE_ESSENCE_POWERS.get(index)
}

pub fn source_stage_for_rank(essence_id: i32, source_rank: u32) -> Option<u32> {
    let next_rank = source_rank.wrapping_add(1);
    if next_rank != SOURCE_STAGE_DISABLED_NEXT_RANK {
        power_record(essence_id, next_rank)?;
    }
    Some(next_rank)
}

pub fn source_stage_for_next_rank(essence_id: i32, next_rank: u32) -> Option<(i32, u32)> {
    (next_rank != SOURCE_STAGE_DISABLED_NEXT_RANK).then_some((essence_id, next_rank))
}

pub fn required_power_records(
    essence_id: i32,
    rank: u32,
) -> Option<(
    &'static AzeriteEssencePowerRecord,
    &'static AzeriteEssencePowerRecord,
)> {
    Some((
        power_record(essence_id, 1)?,
        power_record(essence_id, rank)?,
    ))
}

pub fn selected_essence_spell_ids(
    state: &LuaState,
    essence_id: i32,
    rank_one_power: &AzeriteEssencePowerRecord,
    selected_power: &AzeriteEssencePowerRecord,
) -> LuaResult<(u32, u32)> {
    let (is_major_active, is_active) = active_slot_roles(state, essence_id)?;
    let main_spell = if is_major_active {
        spell_for_selector(
            rank_one_power,
            AzeriteEssenceSpellSelector::MajorDescription,
        )
    } else {
        spell_for_selector(selected_power, AzeriteEssenceSpellSelector::MajorActual)
    };
    let passive_spell = if is_active {
        spell_for_selector(
            rank_one_power,
            AzeriteEssenceSpellSelector::MinorDescription,
        )
    } else {
        spell_for_selector(selected_power, AzeriteEssenceSpellSelector::MinorActual)
    };
    Ok((main_spell, passive_spell))
}

pub fn slot_spell_ids(essence_id: i32, rank: u32, slot: u8) -> Option<(Option<u32>, u32)> {
    essence_record(essence_id)?;
    let (rank_one_power, _) = required_power_records(essence_id, rank)?;
    let main_spell = (slot == 0).then(|| {
        spell_for_selector(
            rank_one_power,
            AzeriteEssenceSpellSelector::MajorDescription,
        )
    });
    let passive_spell = spell_for_selector(
        rank_one_power,
        AzeriteEssenceSpellSelector::MinorDescription,
    );
    Some((main_spell, passive_spell))
}

pub fn selected_ranks(
    state: &LuaState,
    essence_id: i32,
    requested: Option<u32>,
) -> Option<(u32, u32)> {
    let source_rank = match requested {
        Some(rank) => rank,
        None => player_rank_or_list_miss(state, essence_id)?,
    };
    Some((source_rank, source_rank.max(1)))
}

fn player_rank_or_list_miss(state: &LuaState, essence_id: i32) -> Option<u32> {
    let sim = borrow_state(state).ok()?;
    let essences = &sim.azerite_essence.essences;
    if !sim.player.present || essences.is_empty() {
        return None;
    }
    let rank = essences.get(&essence_id).map_or(0, |essence| essence.rank);
    u32::try_from(rank).ok()
}

pub fn selected_source_text(
    state: &LuaState,
    power: &AzeriteEssencePowerRecord,
) -> LuaResult<String> {
    let sim = borrow_state(state)?;
    let source_override = i32::try_from(power.essence_id).ok().and_then(|id| {
        sim.azerite_essence
            .tooltip_source_overrides
            .get(&(id, power.rank))
    });
    let (first, second) = source_override
        .map(|(first, second)| (first.as_str(), second.as_str()))
        .unwrap_or((power.source_alliance, power.source_horde));
    let use_second = sim.player.present
        && !second.is_empty()
        && sim.azerite_essence.source_faction_selector_result == Some(0);
    Ok(if use_second { second } else { first }.to_owned())
}

pub fn append_source_description(state: &mut LuaState, tooltip: Val, source: &str) {
    let line = append_line(state, tooltip, LINE_TYPE_SOURCE_DESCRIPTION, source, None);
    table_set(state, line, "wrapText", Val::Bool(true));
}

pub fn major_power_row_style(next_rank: u32) -> (&'static str, Option<&'static str>) {
    if next_rank < SOURCE_STAGE_DISABLED_NEXT_RANK {
        ("major", Some("AZERITE_ESSENCE_TOOLTIP_MAIN_POWER_INLINE"))
    } else {
        ("gray", None)
    }
}

pub fn player_owns_essence(state: &LuaState, essence_id: i32) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    Ok(sim.player.present
        && sim
            .azerite_essence
            .essences
            .get(&essence_id)
            .is_some_and(|essence| essence.unlocked))
}

pub fn append_source_heading(state: &mut LuaState, tooltip: Val, next_rank: u32) -> LuaResult<()> {
    let heading_key = if next_rank == 1 {
        "SOURCE"
    } else {
        "NEXT_RANK_COLON"
    };
    let heading = localized_source_heading(state, heading_key)?;
    append_line(state, tooltip, LINE_TYPE_ESSENCE_TEXT, &heading, None);
    Ok(())
}

fn localized_source_heading(state: &mut LuaState, key: &str) -> LuaResult<String> {
    let value = crate::c_api::global_val(state, key);
    val_to_string(state, value).ok_or_else(|| {
        rilua::runtime_error(format!(
            "localized Azerite source heading {key} returned no text"
        ))
    })
}

fn active_slot_roles(state: &LuaState, essence_id: i32) -> LuaResult<(bool, bool)> {
    let sim = borrow_state(state)?;
    let mut is_major = false;
    let mut is_active = false;
    for milestone in &sim.azerite_essence.milestones {
        if milestone.active_essence_id == Some(essence_id) {
            is_active = true;
            is_major |= milestone.slot == Some(0);
        }
    }
    Ok((is_major, is_active))
}

pub fn active_essence_for_slot(state: &LuaState, slot: i32) -> Option<i32> {
    borrow_state(state)
        .ok()?
        .azerite_essence
        .milestones
        .iter()
        .find(|milestone| milestone.slot == Some(slot))
        .and_then(|milestone| milestone.active_essence_id)
}

pub fn failed_producer(state: &mut LuaState, error: impl std::fmt::Display) -> LuaResult<u32> {
    crate::lua_api::script_helpers::collect_lua_error(
        state,
        &format!("Azerite Essence tooltip: {error}"),
    );
    no_values()
}

pub fn no_values() -> LuaResult<u32> {
    Ok(0)
}
