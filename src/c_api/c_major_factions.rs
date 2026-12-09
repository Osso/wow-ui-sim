//! `C_MajorFactions` Renown surface consumed by
//! `Blizzard_ActionBar/Shared/ReputationBar.lua`.
//!
//! State sources:
//!
//! - `state.major_factions: HashMap<factionID, MajorFactionData>` —
//!   `GetMajorFactionData(factionID)` returns the matching row, or nil when
//!   the id isn't registered. `ReputationStatusBarMixin:Update` reads
//!   `renownLevel` / `renownLevelThreshold` to drive the bar's blue Renown
//!   look.
//! - `state.major_faction_renown_levels: HashMap<factionID, Vec<RenownLevelInfo>>`
//!   — `GetRenownLevels(factionID)` returns a Lua sequence built from the
//!   matching vec. The mixin uses the **last** entry's `level` to clamp the
//!   bar via `:GetMaxLevel()`. An unknown id yields an empty sequence.

mod data;
pub use data::{MajorFactionData, RenownHighlightInfo};
#[cfg(feature = "client-wowforever")]
mod progression;
#[cfg(feature = "client-wowforever")]
pub use data::ProgressionCaps;
pub(crate) mod legacy_track;
mod renown_admin;
mod renown_rewards;
pub(crate) use renown_admin::register_admin as register_renown_admin;
pub use renown_rewards::RenownRewardInfo;

use crate::c_api::helpers::ensure_namespace;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::{
    borrow_state, call_function_state, create_string, create_table, create_table_with_fields,
    table_set_num, table_set_static,
};
use crate::lua_api::state::RenownLevelInfo;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_bridge::TableBuilder;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register_c_major_factions_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_MajorFactions")?;
    register_renown_query(state, ns)?;
    #[cfg(feature = "client-retail")]
    table_set_rust_fn_static(state, ns, "IsWeeklyRenownCapped", weekly_renown_capped)?;
    #[cfg(feature = "client-wowforever")]
    progression::register(state, ns)?;
    table_set_rust_fn_static(state, ns, "GetMajorFactionData", get_major_faction_data)?;
    table_set_rust_fn_static(state, ns, "GetRenownLevels", get_renown_levels)?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetRenownRewardsForLevel",
        renown_rewards::get_renown_rewards_for_level,
    )?;
    table_set_rust_fn_static(state, ns, "GetMajorFactionIDs", get_major_faction_ids)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    register_display_policy(state, ns)?;
    table_set_rust_fn_static(state, ns, "GetCurrentRenownLevel", get_current_renown_level)?;
    table_set_rust_fn_static(state, ns, "HasMaximumRenown", has_maximum_renown)?;
    Ok(())
}

fn register_renown_query(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    // Forever 70707 MajorFactionsDocumentation.lua:70 has the same structure.
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(
            state,
            ns,
            "GetMajorFactionRenownInfo",
            get_major_faction_renown_info,
        )?;
    }
    Ok(())
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn register_display_policy(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        ns,
        "ShouldDisplayMajorFactionAsJourney",
        should_display_as_journey,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "ShouldUseJourneyRewardTrack",
        should_use_journey_reward_track,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "IsMajorFactionHiddenFromExpansionPage",
        faction_is_hidden,
    )?;
    table_set_rust_fn_static(state, ns, "GetRenownNPCFactionID", renown_npc_faction_id)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-retail")]
    let builder = builder.set_function("SetMajorFactionWeeklyRenownCap", set_weekly_renown_cap)?;
    builder
        .set_function("SetMajorFactionJourneyFlags", set_journey_flags)?
        .set_function("SetMajorFactionHidden", set_faction_hidden)?
        .set_function("SetRenownNPCFactionID", set_renown_npc_faction_id)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
// INFERRED (R88cu): unknown faction IDs return false; native evidence is pending.
fn should_display_as_journey(state: &mut LuaState) -> LuaResult<u32> {
    let should_display = read_journey_flags(state)?.is_some_and(|(display, _)| display);
    state.push(Val::Bool(should_display));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
// INFERRED (R88cu): read each supplied faction's reward-track selection.
fn should_use_journey_reward_track(state: &mut LuaState) -> LuaResult<u32> {
    let should_use_track =
        read_journey_flags(state)?.is_some_and(|(_, use_reward_track)| use_reward_track);
    state.push(Val::Bool(should_use_track));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn read_journey_flags(state: &LuaState) -> LuaResult<Option<(bool, bool)>> {
    let Ok(faction_id) = i64::from_stack(state, 1) else {
        return Ok(None);
    };
    Ok(borrow_state(state)?
        .major_factions
        .get(&faction_id)
        .map(|data| {
            (
                data.should_display_as_journey,
                data.should_use_journey_reward_track,
            )
        }))
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_journey_flags(state: &mut LuaState) -> LuaResult<u32> {
    let faction_id = i64::from_stack(state, 1)?;
    let should_display = bool::from_stack(state, 2)?;
    let should_use_track = bool::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(data) = sim.major_factions.get_mut(&faction_id) else {
        return Err(runtime_error(format!(
            "A_Admin.SetMajorFactionJourneyFlags: unknown faction id {faction_id}"
        )));
    };
    data.should_display_as_journey = should_display;
    data.should_use_journey_reward_track = should_use_track;
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn faction_is_hidden(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let hidden = borrow_state(state)?.major_factions_hidden.contains(&id);
    state.push(Val::Bool(hidden));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn renown_npc_faction_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.renown_npc_faction_id;
    state.push(number(id));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_faction_hidden(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let Val::Bool(hidden) = crate::lua_bridge::stack_val(state, 2) else {
        return Err(runtime_error(
            "A_Admin.SetMajorFactionHidden: expected a boolean",
        ));
    };
    let mut sim = borrow_state_mut(state)?;
    if !sim.major_factions.contains_key(&id) {
        return Err(runtime_error(
            "A_Admin.SetMajorFactionHidden: unknown faction ID",
        ));
    }
    if hidden {
        sim.major_factions_hidden.insert(id);
    } else {
        sim.major_factions_hidden.remove(&id);
    }
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_renown_npc_faction_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if id != 0 && !sim.major_factions.contains_key(&id) {
        return Err(runtime_error(
            "A_Admin.SetRenownNPCFactionID: unknown faction ID",
        ));
    }
    sim.renown_npc_faction_id = id;
    Ok(0)
}

/// `(renown_level, max_level)` for a known faction; `None` for unknown or
/// non-number IDs.
fn renown_progress(state: &mut LuaState) -> LuaResult<Option<(i32, i32)>> {
    let Ok(faction_id) = i64::from_stack(state, 1) else {
        return Ok(None);
    };
    Ok(borrow_state(state)?
        .major_factions
        .get(&faction_id)
        .map(|data| (data.renown_level, data.max_level)))
}

/// Native: every failure path returns 0; there is no -1 sentinel.
fn get_current_renown_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = renown_progress(state)?.map_or(0, |(level, _)| level);
    state.push(number(i64::from(level)));
    Ok(1)
}

/// Native: true when the current level reaches the faction's maximum;
/// unknown factions return false.
fn has_maximum_renown(state: &mut LuaState) -> LuaResult<u32> {
    let capped = renown_progress(state)?.is_some_and(|(level, max)| level >= max);
    state.push(Val::Bool(capped));
    Ok(1)
}

fn get_major_faction_renown_info(state: &mut LuaState) -> LuaResult<u32> {
    let info = match i64::from_stack(state, 1) {
        Ok(faction_id) => read_major_faction_renown_info(state, faction_id)?,
        Err(_) => None,
    };
    let Some(info) = info else {
        // INFERRED (simulator mapping): unknown IDs match GetMajorFactionData.
        state.push(Val::Nil);
        return Ok(1);
    };
    let value = build_major_faction_renown_info(state, info);
    state.push(value);
    Ok(1)
}

fn read_major_faction_renown_info(
    state: &LuaState,
    faction_id: i64,
) -> LuaResult<Option<(i32, i32, i32)>> {
    Ok(borrow_state(state)?
        .major_factions
        .get(&faction_id)
        .map(|data| {
            (
                data.renown_level,
                data.renown_reputation_earned,
                data.renown_level_threshold,
            )
        }))
}

fn build_major_faction_renown_info(
    state: &mut LuaState,
    (level, earned, threshold): (i32, i32, i32),
) -> Val {
    create_table_with_fields(
        state,
        &[
            ("renownLevel", number(i64::from(level))),
            ("renownReputationEarned", number(i64::from(earned))),
            ("renownLevelThreshold", number(i64::from(threshold))),
        ],
    )
}

fn get_major_faction_data(state: &mut LuaState) -> LuaResult<u32> {
    let Ok(faction_id) = i64::from_stack(state, 1) else {
        return Ok(0);
    };
    let Some(data) = borrow_state(state)?
        .major_factions
        .get(&faction_id)
        .cloned()
    else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let table = build_major_faction_data_table(state, &data);
    state.push(table);
    Ok(1)
}

fn get_major_faction_ids(state: &mut LuaState) -> LuaResult<u32> {
    let expansion = i32::from_stack(state, 1).ok();
    let mut ids: Vec<i64> = {
        let s = borrow_state(state)?;
        s.major_factions
            .values()
            .filter(|d| match expansion {
                Some(exp) => d.expansion_filter == exp,
                None => true,
            })
            .map(|d| d.faction_id)
            .collect()
    };
    ids.sort_unstable();
    let sequence = create_table(state);
    let Val::Table(sequence_ref) = sequence else {
        unreachable!("create_table must return a table");
    };
    for (index, id) in ids.iter().enumerate() {
        table_set_num(
            state,
            sequence_ref,
            (index + 1) as f64,
            Val::Num(*id as f64),
        );
    }
    state.push(sequence);
    Ok(1)
}

fn get_renown_levels(state: &mut LuaState) -> LuaResult<u32> {
    let Ok(faction_id) = i64::from_stack(state, 1) else {
        return Ok(0);
    };
    let levels = borrow_state(state)?
        .major_faction_renown_levels
        .get(&faction_id)
        .cloned()
        .unwrap_or_default();
    let sequence = create_table(state);
    let Val::Table(sequence_ref) = sequence else {
        unreachable!("create_table must return a table");
    };
    for (index, level) in levels.iter().enumerate() {
        let entry = build_renown_level_entry(state, level);
        table_set_num(state, sequence_ref, (index + 1) as f64, entry);
    }
    state.push(sequence);
    Ok(1)
}

fn build_major_faction_data_table(state: &mut LuaState, data: &MajorFactionData) -> Val {
    let saved_top = state.top;
    let table = create_table(state);
    state.push(table);
    set_major_faction_numbers(state, table, data);
    set_major_faction_descriptive_fields(state, table, data);
    publish_extract_fields(state, table, data);
    state.top = saved_top;
    table
}

fn set_major_faction_descriptive_fields(state: &mut LuaState, table: Val, data: &MajorFactionData) {
    let name = create_string(state, &data.name);
    let texture_kit = create_string(state, &data.texture_kit);
    let unlock_description = optional_string_val(state, data.unlock_description.as_ref());
    table_set_static(state, table, "name", name);
    table_set_static(state, table, "isUnlocked", Val::Bool(data.is_unlocked));
    table_set_static(state, table, "unlockDescription", unlock_description);
    table_set_static(state, table, "textureKit", texture_kit);
    let faction_font_color = create_faction_font_color(state, data);
    table_set_static(state, table, "factionFontColor", faction_font_color);
}

fn set_major_faction_numbers(state: &mut LuaState, table: Val, data: &MajorFactionData) {
    set_major_faction_identity_numbers(state, table, data);
    set_major_faction_progress_numbers(state, table, data);
    set_major_faction_sound_numbers(state, table, data);
}

fn set_major_faction_identity_numbers(state: &mut LuaState, table: Val, data: &MajorFactionData) {
    table_set_static(state, table, "factionID", number(data.faction_id));
    table_set_static(
        state,
        table,
        "expansionFilter",
        number(data.expansion_filter as i64),
    );
    table_set_static(
        state,
        table,
        "expansionID",
        number(data.expansion_filter as i64),
    );
    table_set_static(state, table, "maxLevel", number(data.max_level as i64));
    table_set_static(state, table, "uiPriority", number(data.ui_priority as i64));
}

fn set_major_faction_progress_numbers(state: &mut LuaState, table: Val, data: &MajorFactionData) {
    table_set_static(
        state,
        table,
        "renownLevel",
        number(data.renown_level as i64),
    );
    table_set_static(
        state,
        table,
        "renownReputationEarned",
        number(data.renown_reputation_earned as i64),
    );
    table_set_static(
        state,
        table,
        "renownLevelThreshold",
        number(data.renown_level_threshold as i64),
    );
}

fn set_major_faction_sound_numbers(state: &mut LuaState, table: Val, data: &MajorFactionData) {
    table_set_static(
        state,
        table,
        "celebrationSoundKit",
        number(data.celebration_sound_kit as i64),
    );
    table_set_static(
        state,
        table,
        "renownFanfareSoundKitID",
        number(data.renown_fanfare_sound_kit_id as i64),
    );
}

fn number(value: i64) -> Val {
    Val::Num(value as f64)
}

fn create_faction_font_color(state: &mut LuaState, data: &MajorFactionData) -> Val {
    let (r, g, b) = data.faction_font_color;
    let color = create_color_mixin(state, r as f64, g as f64, b as f64);
    create_table_with_fields(state, &[("color", color)])
}

fn create_color_mixin(state: &mut LuaState, r: f64, g: f64, b: f64) -> Val {
    let create_color_key = state.gc.intern_string(b"CreateColor");
    let create_color = state
        .gc
        .tables
        .get(state.global)
        .map(|globals| globals.get_str(create_color_key, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    match call_function_state(
        state,
        create_color,
        &[Val::Num(r), Val::Num(g), Val::Num(b), Val::Num(1.0)],
    ) {
        Ok(color) => color,
        Err(_) => create_table_with_fields(
            state,
            &[
                ("r", Val::Num(r)),
                ("g", Val::Num(g)),
                ("b", Val::Num(b)),
                ("a", Val::Num(1.0)),
            ],
        ),
    }
}

fn optional_string_val(state: &mut LuaState, text: Option<&String>) -> Val {
    match text {
        Some(s) => create_string(state, s),
        None => Val::Nil,
    }
}

fn build_renown_level_entry(state: &mut LuaState, level: &RenownLevelInfo) -> Val {
    create_table_with_fields(
        state,
        &[
            ("factionID", Val::Num(level.faction_id as f64)),
            ("level", Val::Num(level.level as f64)),
            ("locked", Val::Bool(level.locked)),
            ("isMilestone", Val::Bool(level.is_milestone)),
            ("isCapstone", Val::Bool(level.is_capstone)),
        ],
    )
}

fn publish_extract_fields(state: &mut LuaState, table: Val, data: &MajorFactionData) {
    let description = create_string(state, &data.description);
    table_set_static(state, table, "description", description);
    table_set_static(
        state,
        table,
        "bountySetID",
        number(i64::from(data.bounty_set_id)),
    );
    table_set_static(
        state,
        table,
        "useJourneyUnlockToast",
        Val::Bool(data.use_journey_unlock_toast),
    );
    // VERIFIED: Forever MajorFactionsDocumentation.lua:271 declares the required flag.
    if cfg!(feature = "client-wowforever") {
        table_set_static(
            state,
            table,
            "hideRenownLevelUpToast",
            Val::Bool(data.hide_renown_level_up_toast),
        );
    }
    publish_optional_faction_ids(state, table, data);
    publish_highlights(state, table, data);
}

fn publish_optional_faction_ids(state: &mut LuaState, table: Val, data: &MajorFactionData) {
    for (key, value) in [
        (
            "renownTrackLevelEffectID",
            data.renown_track_level_effect_id,
        ),
        ("playerCompanionID", data.player_companion_id),
    ] {
        if let Some(value) = value {
            table_set_static(state, table, key, number(i64::from(value)));
        }
    }
}

fn publish_highlights(state: &mut LuaState, table: Val, data: &MajorFactionData) {
    let highlights = create_table(state);
    table_set_static(state, table, "highlights", highlights);
    for (index, highlight) in data.highlights.iter().enumerate() {
        let row = create_table(state);
        crate::c_api::helpers::set_table_array(state, highlights, index as i64 + 1, row);
        let title = create_string(state, &highlight.title);
        table_set_static(state, row, "title", title);
        let description = create_string(state, &highlight.description);
        table_set_static(state, row, "description", description);
        table_set_static(state, row, "level", number(i64::from(highlight.level)));
    }
}

// MajorFactionsDocumentation.lua:141. INFERRED: a supplied weekly cap is inclusive.
#[cfg(feature = "client-retail")]
fn weekly_renown_capped(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let capped = {
        let sim = borrow_state(state)?;
        sim.major_factions
            .get(&id)
            .zip(sim.major_faction_weekly_renown_caps.get(&id))
            .is_some_and(|(row, cap)| row.renown_level >= *cap)
    };
    state.push(Val::Bool(capped));
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn set_weekly_renown_cap(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let cap = Option::<i32>::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if !sim.major_factions.contains_key(&id) {
        return Err(runtime_error("unknown major faction"));
    }
    if let Some(cap) = cap {
        sim.major_faction_weekly_renown_caps.insert(id, cap);
    } else {
        sim.major_faction_weekly_renown_caps.remove(&id);
    }
    Ok(0)
}
