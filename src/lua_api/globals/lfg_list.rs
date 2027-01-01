//! `C_LFGList` namespace — Group Finder search, category, and activity APIs.
//!
//! Backed by `SimState::lfg_category_info`, `lfg_activity_groups`,
//! `lfg_activities`, and `world.premade_listings`.

use crate::c_api::c_lfg_list_active_entry as active_entry;
use crate::c_api::c_lfg_list_members::LfgSearchMember;
use crate::c_api::c_lfg_list_search::answer_application;
use crate::c_api::class_catalog;
pub(crate) mod catalog;
mod counts;

pub use counts::{admin_set_applicant_counts, admin_set_application_counts};

use crate::lua_api::SimState;
use crate::lua_api::game_data::class_info_by_index;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_api::state_types::{LfgApplication, PremadeListing};
use crate::lua_api::timer_layout;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::closure::RustFn;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

/// Send the event to every listener. The stack keeps the arguments alive, because the
/// first listener can start a collection.
pub(crate) fn fire_event_with_args(
    state: &mut LuaState,
    event_name: &str,
    args: Vec<Val>,
) -> LuaResult<()> {
    let saved_top = state.top;
    for &arg in &args {
        state.push(arg);
    }
    let result = dispatch_event_now(state, event_name, &args);
    state.top = saved_top;
    result
}

/// Fire `dispatch` on the next timer tick, as the server reply would arrive.
pub(crate) fn defer_lfg_event(
    state: &mut LuaState,
    dispatch: RustFn,
    label: &'static str,
) -> LuaResult<()> {
    defer_lfg_event_with_id(state, dispatch, label).map(|_| ())
}

pub(crate) fn defer_lfg_event_with_id(
    state: &mut LuaState,
    dispatch: RustFn,
    label: &'static str,
) -> LuaResult<u64> {
    timer_layout::defer_rust_event(state, dispatch, label)
}

/// `GetSearchResultEncounterInfo`: the names of the defeated bosses. Without a listing or a defeated boss
/// it gives no value (VERIFIED on Retail, clean room answer 656, Q17).
fn get_search_result_encounter_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let defeated = premade_listing(state, id)
        .map(|listing| listing.metadata.defeated_encounters)
        .unwrap_or_default();
    if defeated.is_empty() {
        return Ok(0);
    }
    let result = create_table(state);
    for (index, name) in (1..).zip(&defeated) {
        let name = create_string(state, name);
        crate::c_api::helpers::set_table_array(state, result, index, name);
    }
    state.push(result);
    Ok(1)
}

pub(crate) fn premade_listing(state: &LuaState, search_result_id: u32) -> Option<PremadeListing> {
    let sim = borrow_state(state).ok()?;
    if !sim.lfg_search_result_ids.contains(&search_result_id) {
        return None;
    }
    sim.world
        .premade_listings
        .iter()
        .find(|listing| listing.search_result_id == search_result_id)
        .cloned()
}

fn build_search_result_info(state: &mut LuaState, listing: &PremadeListing) -> Val {
    let info = create_table(state);
    set_search_result_identity_fields(state, info, listing);
    set_search_result_activity_fields(state, info, listing);
    set_search_result_size_fields(state, info, listing);
    set_search_result_social_fields(state, info, listing);
    set_search_result_requirement_fields(state, info, listing);
    crate::c_api::c_lfg_list_search::publish(state, info, &listing.metadata);
    info
}

fn set_search_result_identity_fields(state: &mut LuaState, info: Val, listing: &PremadeListing) {
    let name = create_string(state, &listing.name);
    let comment = create_string(state, &listing.comment);
    let leader_name = create_string(state, &listing.leader_name);
    let voice_chat = create_string(state, &listing.voice_chat);
    let party_guid = create_string(state, &listing.party_guid);
    table_set(
        state,
        info,
        "searchResultID",
        Val::Num(listing.search_result_id as f64),
    );
    table_set(state, info, "name", name);
    table_set(state, info, "comment", comment);
    table_set(state, info, "leaderName", leader_name);
    table_set(state, info, "voiceChat", voice_chat);
    // INFERRED: a listing with a voice text and no known service is `Custom` (3).
    let voice_mode = if listing.voice_chat.is_empty() { 0 } else { 3 };
    active_entry::publish_voice_mode(state, info, voice_mode);
    table_set(state, info, "autoAccept", Val::Bool(listing.auto_accept));
    table_set(
        state,
        info,
        "isDelisted",
        Val::Bool(listing.refusal().is_some()),
    );
    table_set(state, info, "partyGUID", party_guid);
}

fn set_search_result_activity_fields(state: &mut LuaState, info: Val, listing: &PremadeListing) {
    // `activityID` is the legacy single-value form; `activityIDs` is the
    // current shape addons read (`searchResultInfo.activityIDs[1]`).
    table_set(
        state,
        info,
        "activityID",
        Val::Num(listing.activity_id as f64),
    );
    let activity_ids = activity_ids_table(state, listing);
    table_set(state, info, "activityIDs", activity_ids);
    active_entry::publish_general_playstyle(state, info, listing.general_playstyle);
    table_set(
        state,
        info,
        "crossFactionListing",
        Val::Bool(listing.cross_faction_listing),
    );
    table_set(
        state,
        info,
        "leaderFactionGroup",
        Val::Num(listing.leader_faction_group as f64),
    );
}

fn activity_ids_table(state: &mut LuaState, listing: &PremadeListing) -> Val {
    let activity_ids = create_table(state);
    let Val::Table(activity_ids_ref) = activity_ids else {
        return activity_ids;
    };
    if let Some(t) = state.gc.tables.get_mut(activity_ids_ref) {
        let _ = t.raw_set(
            Val::Num(1.0),
            Val::Num(listing.activity_id as f64),
            &state.gc.string_arena,
        );
    }
    state.gc.barrier_back(activity_ids_ref);
    activity_ids
}

fn set_search_result_size_fields(state: &mut LuaState, info: Val, listing: &PremadeListing) {
    table_set(
        state,
        info,
        "numMembers",
        Val::Num(listing.num_members() as f64),
    );
    table_set(
        state,
        info,
        "maxMembers",
        Val::Num(listing.max_members as f64),
    );
}

fn set_search_result_social_fields(state: &mut LuaState, info: Val, listing: &PremadeListing) {
    for (key, names) in [
        ("numBNetFriends", &listing.metadata.bnet_friends),
        ("numCharFriends", &listing.metadata.character_friends),
        ("numGuildMates", &listing.metadata.guild_mates),
    ] {
        let count = names.iter().filter(|name| !name.is_empty()).count();
        table_set(state, info, key, Val::Num(count as f64));
    }
}

fn set_search_result_requirement_fields(state: &mut LuaState, info: Val, listing: &PremadeListing) {
    table_set(state, info, "requiredItemLevel", Val::Num(0.0));
    table_set(state, info, "requiredHonorLevel", Val::Num(0.0));
    table_set(state, info, "requiredDungeonScore", Val::Num(0.0));
    table_set(state, info, "requiredPvpRating", Val::Num(0.0));
    table_set(
        state,
        info,
        "questID",
        Val::Num(listing.metadata.quest_id.unwrap_or(0) as f64),
    );
    table_set(state, info, "age", Val::Num(0.0));
    table_set(state, info, "isWarMode", Val::Bool(false));
    set_patch_12_1_search_result_fields(state, info);
}

#[cfg(modern_retail_api)]
fn set_patch_12_1_search_result_fields(state: &mut LuaState, info: Val) {
    table_set(state, info, "censored", Val::Bool(false));
}

#[cfg(not(modern_retail_api))]
fn set_patch_12_1_search_result_fields(_state: &mut LuaState, _info: Val) {}

fn get_search_result_info(state: &mut LuaState) -> LuaResult<u32> {
    let search_result_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as u32;
    let Some(listing) = premade_listing(state, search_result_id) else {
        return Ok(0);
    };
    let info = build_search_result_info(state, &listing);
    state.push(info);
    Ok(1)
}

fn has_search_result_info(state: &mut LuaState) -> LuaResult<u32> {
    let search_result_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as u32;
    let found = premade_listing(state, search_result_id).is_some();
    state.push(Val::Bool(found));
    Ok(1)
}

fn get_search_results(state: &mut LuaState) -> LuaResult<u32> {
    let search_result_ids = {
        let sim = borrow_state(state)?;
        sim.lfg_search_result_ids.clone()
    };
    let results = create_table(state);
    if let Val::Table(table_ref) = results {
        for (index, search_result_id) in search_result_ids.iter().enumerate() {
            if let Some(table) = state.gc.tables.get_mut(table_ref) {
                let _ = table.raw_set(
                    Val::Num(index as f64 + 1.0),
                    Val::Num(*search_result_id as f64),
                    &state.gc.string_arena,
                );
            }
        }
        state.gc.barrier_back(table_ref);
    }
    state.push(Val::Num(search_result_ids.len() as f64));
    state.push(results);
    Ok(2)
}

/// `GetFilteredSearchResults()` → `(totalResults, results)`. Mirrors
/// `GetSearchResults` once the user has applied filters in the panel —
/// the sim does not model server-side filter state, so the panel sees
/// every seeded listing.
fn get_filtered_search_results(state: &mut LuaState) -> LuaResult<u32> {
    get_search_results(state)
}

/// `GetSearchResultMemberCounts(resultID)` → display data table.
///
/// Shape consumed by `LFGListGroupDataDisplay_Update`:
///   `{ TANK = n, HEALER = n, DAMAGER = n, NOROLE = n, WARRIOR = n, ...,
///      classesByRole = { TANK = { WARRIOR = n, ... }, ... },
///      leaversByClass = { WARRIOR = n, ... } }`
///
/// `LFGListGroupDataDisplayEnumerate_Update` reads `displayData.NOROLE`
/// without a nil-guard (`numPlayers = TANK + HEALER + DAMAGER + NOROLE`),
/// so every key must be a number, not nil.
fn get_search_result_member_counts(state: &mut LuaState) -> LuaResult<u32> {
    let search_result_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as u32;
    let Some(listing) = premade_listing(state, search_result_id) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let display = create_table(state);
    set_search_result_role_counts(state, display, &listing);
    set_open_role_counts(state, display, &listing)?;
    set_class_counts(state, display, &listing.members);
    let classes_by_role = create_table(state);
    table_set(state, display, "classesByRole", classes_by_role);
    for role in ["TANK", "HEALER", "DAMAGER"] {
        let classes = create_table(state);
        table_set(state, classes_by_role, role, classes);
        set_class_counts(state, classes, listing.members_with_role(role));
    }
    let leavers = create_table(state);
    table_set(state, display, "leaversByClass", leavers);
    state.push(display);
    Ok(1)
}

fn set_search_result_role_counts(state: &mut LuaState, display: Val, listing: &PremadeListing) {
    for role in ["TANK", "HEALER", "DAMAGER", "NOROLE"] {
        let count = f64::from(listing.role_count(role));
        table_set(state, display, role, Val::Num(count));
    }
}

/// One number for each class. The stock rows that show classes read each class without a nil check.
fn set_class_counts<'a>(
    state: &mut LuaState,
    table: Val,
    members: impl IntoIterator<Item = &'a LfgSearchMember>,
) {
    let ids = class_catalog::selected_ids();
    let files = ids.iter().map(|&id| class_info_by_index(id).1);
    let mut counts: Vec<_> = files.map(|file| (file, 0u32)).collect();
    for member in members {
        let class = counts
            .iter_mut()
            .find(|(file, _)| *file == member.class_filename);
        if let Some((_, count)) = class {
            *count += 1;
        }
    }
    for (file, count) in counts {
        table_set(state, table, file, Val::Num(f64::from(count)));
    }
}

// INFERRED: only five-player dungeons use the original VanillaStyle 1/1/3 expectations.
fn set_open_role_counts(
    state: &mut LuaState,
    display: Val,
    listing: &PremadeListing,
) -> LuaResult<()> {
    let (capacity, dungeon) = borrow_state(state)?
        .lfg_activities
        .iter()
        .find(|activity| activity.activity_id == listing.activity_id)
        .map_or((0, false), |a| {
            (a.max_players, a.category_id == 2 && a.max_players == 5)
        });
    let open = (capacity - listing.num_members()).max(0);
    let remaining = |expected: i32, assigned: i32| {
        if dungeon {
            open.min((expected - assigned).max(0))
        } else {
            open
        }
    };
    for (key, count) in [
        ("TANK_REMAINING", remaining(1, listing.role_count("TANK"))),
        (
            "HEALER_REMAINING",
            remaining(1, listing.role_count("HEALER")),
        ),
        (
            "DAMAGER_REMAINING",
            remaining(3, listing.role_count("DAMAGER")),
        ),
    ] {
        table_set(state, display, key, Val::Num(f64::from(count)));
    }
    Ok(())
}

/// `GetGroupLeaverCountsByRole()` → `(tank, healer, damager)`. Sim has
/// no group-history model, so report zero leavers in every role.
fn get_group_leaver_counts_by_role(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    Ok(3)
}

/// `GetApplications()` → array of `searchResultID` for every pending
/// application the player has submitted.
fn get_applications(state: &mut LuaState) -> LuaResult<u32> {
    let result_ids = {
        let sim = borrow_state(state)?;
        sim.lfg_applications
            .iter()
            .map(|app| app.search_result_id)
            .collect::<Vec<_>>()
    };
    let result = create_table(state);
    if let Val::Table(table_ref) = result {
        for (index, rid) in result_ids.iter().enumerate() {
            if let Some(t) = state.gc.tables.get_mut(table_ref) {
                let _ = t.raw_set(
                    Val::Num(index as f64 + 1.0),
                    Val::Num(*rid as f64),
                    &state.gc.string_arena,
                );
            }
        }
        state.gc.barrier_back(table_ref);
    }
    state.push(result);
    Ok(1)
}

/// INFERRED (R88g8; native evidence pending): unset quest capability is false.
fn can_create_quest_group(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<i32>::from_stack(state, 1)?.unwrap_or_default();
    let can_create = borrow_state(state)?
        .quest_log_entries
        .group_creation_by_quest
        .get(&quest_id)
        .copied()
        .unwrap_or(false);
    state.push(rilua::Val::Bool(can_create));
    Ok(1)
}

fn can_create_scenario_group(_state: &mut LuaState) -> LuaResult<u32> {
    _state.push(rilua::Val::Bool(false));
    Ok(1)
}

/// `GetApplicationInfo(searchResultID)` →
///   `(applicationID, applicationStatus, pendingStatus, applicationDuration, role)`.
///
/// Returns the `"none"` status (not nil) when no application exists for
/// `resultID` — the panel's search-entry render does
/// `isApplication = (appStatus ~= "none" or pendingStatus)`, so a nil
/// status would mark every browsed result as an active application.
fn get_application_info(state: &mut LuaState) -> LuaResult<u32> {
    let search_result_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as u32;
    let app_opt = borrow_state(state)?
        .lfg_applications
        .iter()
        .find(|a| a.search_result_id == search_result_id)
        .cloned();
    let Some(app) = app_opt else {
        state.push(Val::Num(0.0));
        let none_str = create_string(state, "none");
        state.push(none_str);
        state.push(Val::Nil);
        state.push(Val::Num(0.0));
        let empty = create_string(state, "");
        state.push(empty);
        return Ok(5);
    };
    state.push(Val::Num(app.application_id as f64));
    let status_val = create_string(state, &app.status);
    state.push(status_val);
    match &app.pending_status {
        Some(s) => {
            let v = create_string(state, s);
            state.push(v);
        }
        None => state.push(Val::Nil),
    }
    state.push(Val::Num(app.duration));
    let role_val = create_string(state, &app.role);
    state.push(role_val);
    Ok(5)
}

/// `ApplyToGroup(searchResultID, tank, healer, damager)` — submit an
/// application. VERIFIED on Retail (clean room answer 580): a result with an application status is
/// left alone; a full or delisted result is not refused here. The simulated server answers at once.
fn apply_to_group(state: &mut LuaState) -> LuaResult<u32> {
    let search_result_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as u32;
    let tank = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
    let healer = Option::<bool>::from_stack(state, 3)?.unwrap_or(false);
    let damager = Option::<bool>::from_stack(state, 4)?.unwrap_or(false);
    let role = selected_application_role(tank, healer, damager);
    if !can_apply_to(&*borrow_state(state)?, search_result_id) {
        return Ok(0);
    }
    create_lfg_application(state, search_result_id, role)?;
    fire_search_result_updated(state, search_result_id)?;
    answer_application(state, search_result_id)?;
    Ok(0)
}

fn selected_application_role(tank: bool, healer: bool, damager: bool) -> String {
    if tank {
        "TANK"
    } else if healer {
        "HEALER"
    } else if damager {
        "DAMAGER"
    } else {
        ""
    }
    .to_string()
}

fn can_apply_to(sim: &SimState, search_result_id: u32) -> bool {
    sim.lfg_search_result_ids.contains(&search_result_id)
        && !sim
            .lfg_applications
            .iter()
            .any(|application| application.search_result_id == search_result_id)
}

fn create_lfg_application(
    state: &mut LuaState,
    search_result_id: u32,
    role: String,
) -> LuaResult<()> {
    let now = borrow_state(state)?.clock_elapsed().as_secs_f64();
    let mut sim = borrow_state_mut(state)?;
    let app_id = sim.lfg_next_application_id;
    sim.lfg_next_application_id += 1;
    sim.lfg_applications.push(LfgApplication {
        application_id: app_id,
        search_result_id,
        status: "none".to_string(),
        pending_status: Some("applied".to_string()),
        start_time: now,
        duration: 120.0,
        role,
    });
    Ok(())
}

/// `statuses`: the new one and the old one. The order is VERIFIED on Retail (clean room answer 580).
pub(crate) fn fire_lfg_application_events(
    state: &mut LuaState,
    search_result_id: u32,
    listing_name: &str,
    statuses: [&str; 2],
) -> LuaResult<()> {
    fire_search_result_updated(state, search_result_id)?;
    let [new_status, old_status] = statuses.map(|status| create_string(state, status));
    let group_name = create_string(state, listing_name);
    fire_event_with_args(
        state,
        "LFG_LIST_APPLICATION_STATUS_UPDATED",
        vec![
            Val::Num(search_result_id as f64),
            new_status,
            old_status,
            group_name,
        ],
    )
}

pub(crate) fn fire_search_result_updated(
    state: &mut LuaState,
    search_result_id: u32,
) -> LuaResult<()> {
    fire_event_with_args(
        state,
        "LFG_LIST_SEARCH_RESULT_UPDATED",
        vec![Val::Num(search_result_id as f64)],
    )
}

/// `CancelApplication(searchResultID)` — cancel a pending application.
/// Removes the entry from `lfg_applications` and fires the status-update
/// event so the panel transitions the row back to its non-application
/// rendering branch.
fn cancel_application(state: &mut LuaState) -> LuaResult<u32> {
    let search_result_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as u32;
    let listing_name = {
        let mut sim = borrow_state_mut(state)?;
        let pos = sim
            .lfg_applications
            .iter()
            .position(|a| a.search_result_id == search_result_id);
        let Some(idx) = pos else {
            return Ok(0);
        };
        sim.lfg_applications.remove(idx);
        sim.world
            .premade_listings
            .iter()
            .find(|l| l.search_result_id == search_result_id)
            .map(|l| l.name.clone())
            .unwrap_or_default()
    };
    let new_status = create_string(state, "cancelled");
    let old_status = create_string(state, "applied");
    let group_name = create_string(state, &listing_name);
    fire_event_with_args(
        state,
        "LFG_LIST_APPLICATION_STATUS_UPDATED",
        vec![
            Val::Num(search_result_id as f64),
            new_status,
            old_status,
            group_name,
        ],
    )?;
    Ok(0)
}

fn ensure_c_lfg_list_table(state: &mut LuaState) -> GcRef<Table> {
    let key = state.gc.intern_string_static(b"C_LFGList");
    let global = state.global;
    let existing = state
        .gc
        .tables
        .get(global)
        .map(|t| t.get_str(key, &state.gc.string_arena));
    if let Some(Val::Table(r)) = existing {
        return r;
    }
    let new_val = create_table(state);
    let Val::Table(new_ref) = new_val else {
        unreachable!("create_table must return a table");
    };
    if let Some(global_table) = state.gc.tables.get_mut(global) {
        let _ = global_table.raw_set(Val::Str(key), new_val, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
    new_ref
}

fn register_lfg_list_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
    methods: &[(&'static str, RustFn)],
) -> LuaResult<()> {
    for (name, method) in methods {
        table_set_rust_fn_static(state, table_ref, name, *method)?;
    }
    Ok(())
}

fn register_search_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            ("GetSearchResultInfo", get_search_result_info),
            ("HasSearchResultInfo", has_search_result_info),
            ("GetSearchResults", get_search_results),
            ("GetFilteredSearchResults", get_filtered_search_results),
            (
                "GetSearchResultMemberCounts",
                get_search_result_member_counts,
            ),
            (
                "GetGroupLeaverCountsByRole",
                get_group_leaver_counts_by_role,
            ),
            ("Search", crate::c_api::c_lfg_list_search::search),
            (
                "GetSearchResultEncounterInfo",
                get_search_result_encounter_info,
            ),
        ],
    )?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        register_lfg_list_methods(
            state,
            table_ref,
            &[
                (
                    "ClearSearchTextFields",
                    crate::c_api::c_lfg_list_search::clear_search_text_fields,
                ),
                (
                    "SetSearchToActivity",
                    crate::c_api::c_lfg_list_search::set_search_to_activity,
                ),
                (
                    "SetSearchToQuestID",
                    crate::c_api::c_lfg_list_search::set_search_to_quest,
                ),
            ],
        )?;
        table_set_rust_fn_static(
            state,
            table_ref,
            "ClearSearchResults",
            crate::c_api::c_lfg_list_search::clear_search_results,
        )?;
    }
    Ok(())
}

#[cfg(modern_retail_api)]
fn confirm_censored_active_entry(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

#[cfg(modern_retail_api)]
fn does_censored_text_match(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn is_censored_active_entry_unresolved(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn reveal_censored_active_entry(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

#[cfg(modern_retail_api)]
fn reveal_censored_search_result(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn register_listing_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            #[cfg(modern_retail_api)]
            ("ConfirmCensoredActiveEntry", confirm_censored_active_entry),
            #[cfg(modern_retail_api)]
            ("DoesCensoredTextMatch", does_censored_text_match),
            #[cfg(modern_retail_api)]
            (
                "IsCensoredActiveEntryUnresolved",
                is_censored_active_entry_unresolved,
            ),
            #[cfg(modern_retail_api)]
            ("RevealCensoredActiveEntry", reveal_censored_active_entry),
            #[cfg(modern_retail_api)]
            ("RevealCensoredSearchResult", reveal_censored_search_result),
            ("GetNumApplications", counts::get_num_applications),
            ("GetNumApplicants", counts::get_num_applicants),
            ("CreateListing", active_entry::create_listing),
            ("UpdateListing", active_entry::update_listing),
            ("RemoveListing", active_entry::remove_listing),
            ("GetApplications", get_applications),
            ("GetApplicationInfo", get_application_info),
            ("ApplyToGroup", apply_to_group),
            ("CancelApplication", cancel_application),
        ],
    )
}

fn register_capability_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            (
                "GetPremadeGroupFinderStyle",
                crate::c_api::c_lfg_info::get_premade_group_finder_style,
            ),
            ("CanCreateQuestGroup", can_create_quest_group),
            ("CanCreateScenarioGroup", can_create_scenario_group),
            (
                "IsPremadeGroupFinderEnabled",
                crate::c_api::c_lfg_info::is_group_finder_enabled,
            ),
            ("HasActivityList", catalog::has_activity_list),
            ("HasActiveEntryInfo", active_entry::has_active_entry_info),
            ("GetActiveEntryInfo", active_entry::get_active_entry_info),
            ("GetAvailableRoles", catalog::get_available_roles),
        ],
    )
}

fn register_activity_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    if cfg!(group_finder_api) {
        crate::c_api::c_lfg_list_creation::register_editor_methods(state)?;
    }
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            ("GetActivityInfoTable", catalog::get_activity_info_table),
            ("GetAvailableCategories", catalog::get_available_categories),
            ("GetLfgCategoryInfo", catalog::get_lfg_category_info),
            (
                "GetAvailableActivityGroups",
                catalog::get_available_activity_groups,
            ),
            ("GetAvailableActivities", catalog::get_available_activities),
            ("GetActivityGroupInfo", catalog::get_activity_group_info),
            ("GetActivityFullName", catalog::get_activity_full_name),
            ("GetPlaystyleString", catalog::get_playstyle_string),
        ],
    )
}

fn register_filter_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    crate::c_api::lfg_languages::register(state, table_ref)?;
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            ("GetAdvancedFilter", catalog::get_advanced_filter),
            (
                "SaveAdvancedFilter",
                crate::c_api::c_lfg_list_filter::save_advanced_filter,
            ),
        ],
    )
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    let state = lua.state_mut();
    let table_ref = ensure_c_lfg_list_table(state);
    register_search_methods(state, table_ref)?;
    register_quest_and_report_methods(state, table_ref)?;
    register_listing_methods(state, table_ref)?;
    register_capability_methods(state, table_ref)?;
    register_activity_methods(state, table_ref)?;
    register_filter_methods(state, table_ref)?;
    if cfg!(modern_retail_api) {
        register_scenario_methods(state, table_ref)?;
    }
    if cfg!(group_finder_api) {
        register_invite_methods(state, table_ref)?;
    }
    // Retail, and every client that ships the Vanilla-style listing frame.
    if crate::client_profile::ACTIVE.uses_retail_model()
        || crate::c_api::c_lfg_list_roles::has_solo_roles()
    {
        register_creation_methods(state, table_ref)?;
    }
    #[cfg(any(modern_retail_api, classic_client_api))]
    register_member_methods(state, table_ref)?;
    crate::c_api::c_lfg_list_applicants::register(state)
}

/// Forever 70707 `LFGListInfoDocumentation.lua:54-68,411-443`; the
/// undeclared `RequestAvailableActivities` is called by the shipped
/// `Blizzard_LFGVanilla_ParentFrame.lua:55`.
fn register_quest_and_report_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    #[cfg(group_finder_api)]
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetActivityIDForQuestID",
        crate::c_api::c_lfg_list_search::activity_for_quest,
    )?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        table_set_rust_fn_static(
            state,
            table_ref,
            "ReportGroupAsAdvertisement",
            crate::c_api::c_lfg_list_search::report_advertisement,
        )?;
    }
    Ok(())
}

fn register_creation_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    use crate::c_api::c_lfg_list_creation as creation;
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            (
                "ClearApplicationTextFields",
                creation::clear_application_text_fields,
            ),
            (
                "ClearCreationTextFields",
                creation::clear_creation_text_fields,
            ),
            (
                "CopyActiveEntryInfoToCreationFields",
                creation::copy_active_entry_info_to_creation_fields,
            ),
            ("RequestAvailableActivities", request_available_activities),
        ],
    )
}

#[cfg(any(modern_retail_api, classic_client_api))]
fn register_member_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    use crate::c_api::c_lfg_list_members as members;
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            (
                "GetSearchResultLeaderInfo",
                members::get_search_result_leader_info,
            ),
            (
                "GetSearchResultPlayerInfo",
                members::get_search_result_player_info,
            ),
        ],
    )
}

/// INFERRED (R-request pending): the server answers the activity request
/// with `LFG_LIST_AVAILABILITY_UPDATE`, which the Vanilla-style listing and
/// browse frames register (`Blizzard_LFGVanilla_Listing.lua:34,120`).
fn request_available_activities(state: &mut LuaState) -> LuaResult<u32> {
    defer_lfg_event(
        state,
        dispatch_availability_update,
        "C_LFGList.AvailableActivities",
    )?;
    Ok(0)
}

fn dispatch_availability_update(state: &mut LuaState) -> LuaResult<u32> {
    fire_event_with_args(state, "LFG_LIST_AVAILABILITY_UPDATE", Vec::new())?;
    Ok(0)
}

fn register_scenario_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    use crate::c_api::c_lfg_list_search as search;
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            (
                "CreateScenarioListing",
                active_entry::create_scenario_listing,
            ),
            ("SetSearchToScenarioID", search::set_search_to_scenario),
        ],
    )
}

fn register_invite_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    use crate::c_api::c_lfg_list_search as search;
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            ("GetSearchResultFriends", search::search_result_friends),
            ("AcceptInvite", search::accept_invite),
            ("DeclineInvite", search::decline_invite),
        ],
    )
}
