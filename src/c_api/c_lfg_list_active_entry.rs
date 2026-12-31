//! The player's own listing: `CreateListing` / `UpdateListing` / `RemoveListing`
//! mutate `SimState::lfg_active_entry`; `GetActiveEntryInfo` publishes it as
//! `LfgEntryData`. `LFG_LIST_ACTIVE_ENTRY_UPDATE` is deferred to the next timer
//! tick because the real event arrives after the server round trip.

use crate::lua_api::globals::lfg_list::catalog::u32_array_table;
use crate::lua_api::globals::lfg_list::{defer_lfg_event, fire_event_with_args};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set,
};
use crate::lua_api::state_types::LfgActiveEntry;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

fn number_field(state: &mut LuaState, data: Val, name: &str) -> LuaResult<Option<f64>> {
    match table_get(state, data, name) {
        Val::Nil => Ok(None),
        Val::Num(value) if value.is_finite() => Ok(Some(value)),
        _ => Err(runtime_error(format!(
            "LfgListingCreateData.{name} must be a number"
        ))),
    }
}

fn bool_field(state: &mut LuaState, data: Val, name: &str) -> LuaResult<bool> {
    match table_get(state, data, name) {
        Val::Nil => Ok(false),
        Val::Bool(value) => Ok(value),
        _ => Err(runtime_error(format!(
            "LfgListingCreateData.{name} must be a boolean"
        ))),
    }
}

fn activity_ids(state: &mut LuaState, data: Val) -> LuaResult<Vec<u32>> {
    let ids = table_get(state, data, "activityIDs");
    let Val::Table(reference) = ids else {
        return Err(runtime_error(
            "LfgListingCreateData.activityIDs must be a table",
        ));
    };
    let table = state
        .gc
        .tables
        .get(reference)
        .ok_or_else(|| runtime_error("LfgListingCreateData.activityIDs is not a live table"))?;
    let mut out = Vec::new();
    for index in 1.. {
        match table.get_int(index) {
            Val::Nil => break,
            Val::Num(id) => out.push(id as u32),
            _ => {
                return Err(runtime_error(
                    "LfgListingCreateData.activityIDs entries must be numbers",
                ));
            }
        }
    }
    Ok(out)
}

fn read_create_data(state: &mut LuaState) -> LuaResult<LfgActiveEntry> {
    let data = stack_val(state, 1);
    if !matches!(data, Val::Table(_)) {
        return Err(runtime_error(
            "listing requires an LfgListingCreateData table",
        ));
    }
    let text = crate::c_api::c_lfg_list_creation::read_creation_text(state)?;
    let created_at = borrow_state(state)?.clock_now();
    Ok(LfgActiveEntry {
        activity_ids: activity_ids(state, data)?,
        scenario_id: None,
        quest_id: number_field(state, data, "questID")?.map(|id| id as i32),
        auto_accept: bool_field(state, data, "isAutoAccept")?,
        cross_faction_listing: bool_field(state, data, "isCrossFactionListing")?,
        private_group: bool_field(state, data, "isPrivateGroup")?,
        new_player_friendly: bool_field(state, data, "newPlayerFriendly")?,
        playstyle: number_field(state, data, "playstyle")?.unwrap_or(0.0) as i32,
        general_playstyle: read_enum_field(state, data, "generalPlaystyle", 4)?,
        voice_mode: read_voice_mode(state, data)?,
        required_dungeon_score: number_field(state, data, "requiredDungeonScore")?.unwrap_or(0.0),
        required_item_level: number_field(state, data, "requiredItemLevel")?.unwrap_or(0.0),
        required_pvp_rating: number_field(state, data, "requiredPvpRating")?.unwrap_or(0.0),
        censored: false,
        created_at,
        text,
    })
}

/// `CreateListing(createData)` -> success. Fails while a listing is active.
pub(crate) fn create_listing(state: &mut LuaState) -> LuaResult<u32> {
    let entry = read_create_data(state)?;
    create_entry(state, entry)
}

fn create_entry(state: &mut LuaState, entry: LfgActiveEntry) -> LuaResult<u32> {
    let created = {
        let mut sim = borrow_state_mut(state)?;
        let free = sim.lfg_active_entry.is_none();
        if free {
            sim.lfg_active_entry = Some(entry);
        }
        free
    };
    if created {
        defer_lfg_event(state, dispatch_created, "C_LFGList.ActiveEntryCreated")?;
    }
    state.push(Val::Bool(created));
    Ok(1)
}

/// `UpdateListing(createData)` -> success. Keeps creation time and moderation
/// state; fails without an active listing.
pub(crate) fn update_listing(state: &mut LuaState) -> LuaResult<u32> {
    let entry = read_create_data(state)?;
    let updated = {
        let mut sim = borrow_state_mut(state)?;
        match sim.lfg_active_entry.as_mut() {
            Some(active) => {
                *active = LfgActiveEntry {
                    scenario_id: active.scenario_id,
                    censored: active.censored,
                    created_at: active.created_at,
                    ..entry
                };
                true
            }
            None => false,
        }
    };
    if updated {
        defer_lfg_event(state, dispatch_updated, "C_LFGList.ActiveEntryUpdated")?;
    }
    state.push(Val::Bool(updated));
    Ok(1)
}

pub(crate) fn remove_listing(state: &mut LuaState) -> LuaResult<u32> {
    let removed = {
        let mut sim = borrow_state_mut(state)?;
        let removed = sim.lfg_active_entry.take().is_some();
        if removed && !sim.lfg_applicants.is_empty() {
            sim.lfg_applicants.clear();
            super::c_lfg_list_applicants::update_counts(&mut sim);
        }
        removed
    };
    if removed {
        defer_lfg_event(state, dispatch_removed, "C_LFGList.ActiveEntryRemoved")?;
    }
    Ok(0)
}

fn dispatch_created(state: &mut LuaState) -> LuaResult<u32> {
    fire_event_with_args(state, "LFG_LIST_ACTIVE_ENTRY_UPDATE", vec![Val::Bool(true)])?;
    Ok(0)
}

// INFERRED: an in-place update reports created=false.
fn dispatch_updated(state: &mut LuaState) -> LuaResult<u32> {
    fire_event_with_args(
        state,
        "LFG_LIST_ACTIVE_ENTRY_UPDATE",
        vec![Val::Bool(false)],
    )?;
    Ok(0)
}

fn dispatch_removed(state: &mut LuaState) -> LuaResult<u32> {
    fire_event_with_args(state, "LFG_LIST_ACTIVE_ENTRY_UPDATE", Vec::new())?;
    Ok(0)
}

pub(crate) fn has_active_entry_info(state: &mut LuaState) -> LuaResult<u32> {
    let has = borrow_state(state)?.lfg_active_entry.is_some();
    state.push(Val::Bool(has));
    Ok(1)
}

/// `GetActiveEntryInfo()` -> `LfgEntryData`, or nothing without a listing.
pub(crate) fn get_active_entry_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(entry) = borrow_state(state)?.lfg_active_entry.clone() else {
        return Ok(0);
    };
    let info = create_table(state);
    state.push(info);
    let ids = u32_array_table(state, &entry.activity_ids);
    table_set(state, info, "activityIDs", ids);
    let elapsed = borrow_state(state)?
        .clock_now()
        .saturating_duration_since(entry.created_at)
        .as_secs() as f64;
    set_entry_fields(state, info, &entry, elapsed);
    Ok(1)
}

fn set_entry_fields(state: &mut LuaState, info: Val, entry: &LfgActiveEntry, elapsed: f64) {
    for (name, text) in [
        ("name", &entry.text.name),
        ("comment", &entry.text.comment),
        ("voiceChat", &entry.text.voice_chat),
    ] {
        let value = create_string(state, text);
        table_set(state, info, name, value);
    }
    for (name, value) in [
        ("requiredItemLevel", entry.required_item_level),
        // INFERRED: honor-level requirements are not part of LfgListingCreateData.
        ("requiredHonorLevel", 0.0),
        ("requiredDungeonScore", entry.required_dungeon_score),
        ("requiredPvpRating", entry.required_pvp_rating),
        ("playstyle", f64::from(entry.playstyle)),
        // INFERRED: duration is whole seconds since the listing was created.
        ("duration", elapsed),
    ] {
        table_set(state, info, name, Val::Num(value));
    }
    publish_general_playstyle(state, info, entry.general_playstyle);
    publish_voice_mode(state, info, entry.voice_mode);
    if let Some(quest_id) = entry.quest_id {
        table_set(state, info, "questID", Val::Num(f64::from(quest_id)));
    }
    for (name, value) in [
        ("autoAccept", entry.auto_accept),
        ("privateGroup", entry.private_group),
        ("isCrossFactionListing", entry.cross_faction_listing),
        ("newPlayerFriendly", entry.new_player_friendly),
    ] {
        table_set(state, info, name, Val::Bool(value));
    }
    set_patch_12_1_entry_fields(state, info, entry);
}

#[cfg(feature = "retail-12-1-0")]
fn set_patch_12_1_entry_fields(state: &mut LuaState, info: Val, entry: &LfgActiveEntry) {
    table_set(state, info, "censored", Val::Bool(entry.censored));
}

#[cfg(not(feature = "retail-12-1-0"))]
fn set_patch_12_1_entry_fields(_state: &mut LuaState, _info: Val, _entry: &LfgActiveEntry) {}

/// An enum field with the values 0 to `last`; 0 when it is absent.
fn read_enum_field(state: &mut LuaState, data: Val, name: &str, last: i32) -> LuaResult<i32> {
    let value = number_field(state, data, name)?.unwrap_or(0.0);
    if value.fract() != 0.0 || !(0.0..=f64::from(last)).contains(&value) {
        return Err(runtime_error(format!(
            "LfgListingCreateData.{name} must be an enum value from 0 to {last}"
        )));
    }
    Ok(value as i32)
}

/// Only PTR and Forever have `voiceMode` in `LfgListingCreateData`, `LfgEntryData` and `LfgSearchResultData`.
const HAS_VOICE_MODE: bool = cfg!(any(feature = "client-ptr", feature = "client-wowforever"));

fn read_voice_mode(state: &mut LuaState, data: Val) -> LuaResult<i32> {
    if !HAS_VOICE_MODE {
        return Ok(0);
    }
    read_enum_field(state, data, "voiceMode", 3)
}

pub(crate) fn publish_voice_mode(state: &mut LuaState, info: Val, value: i32) {
    if HAS_VOICE_MODE {
        table_set(state, info, "voiceMode", Val::Num(f64::from(value)));
    }
}

pub(crate) fn publish_general_playstyle(state: &mut LuaState, info: Val, value: i32) {
    // INFERRED: enum None (0) means no optional output preference. The input
    // default remains documented None; no listing/search record is synthesized.
    if value != 0 {
        table_set(state, info, "generalPlaystyle", Val::Num(f64::from(value)));
    }
}

// VERIFIED (R88h188): zero/missing scenario records reject; additional native checks are UNKNOWN.
// LFGListInfoDocumentation.lua:86-103. INFERRED: same listing lifecycle,
// with a scenario association instead of a quest association.
pub(crate) fn create_scenario_listing(state: &mut LuaState) -> LuaResult<u32> {
    let activity = u32::from_stack(state, 1)?;
    let item_level = f64::from_stack(state, 2)?;
    let auto_accept = bool::from_stack(state, 3)?;
    let private_group = bool::from_stack(state, 4)?;
    let scenario_id = u32::from_stack(state, 5)?;
    if scenario_id == 0
        || !borrow_state(state)?
            .world
            .premade_scenario_names
            .contains_key(&scenario_id)
    {
        state.push(Val::Bool(false));
        return Ok(1);
    }
    let entry = scenario_entry(
        state,
        activity,
        item_level,
        auto_accept,
        private_group,
        scenario_id,
    )?;
    create_entry(state, entry)
}

fn scenario_entry(
    state: &mut LuaState,
    activity: u32,
    item_level: f64,
    auto_accept: bool,
    private_group: bool,
    scenario_id: u32,
) -> LuaResult<LfgActiveEntry> {
    let text = crate::c_api::c_lfg_list_creation::read_creation_text(state)?;
    let created_at = borrow_state(state)?.clock_now();
    Ok(LfgActiveEntry {
        activity_ids: vec![activity],
        scenario_id: Some(scenario_id),
        quest_id: None,
        auto_accept,
        private_group,
        required_item_level: item_level,
        created_at,
        text,
        cross_faction_listing: false,
        new_player_friendly: false,
        playstyle: 0,
        general_playstyle: 0,
        voice_mode: 0,
        required_dungeon_score: 0.0,
        required_pvp_rating: 0.0,
        censored: false,
    })
}
