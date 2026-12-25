//! Character-select globals of the Classic screens (Mists, Era, Anniversary),
//! read from the same roster as the Retail Glue globals. The Mainline screens
//! share `IsCharacterVASLocked`.

use crate::c_api::c_character_creation::classic_glue::{self, EventArg};
use crate::c_api::c_login::character_roster::{
    CharacterRecord, character_count, edit_roster, slots_for_sim,
};
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, table_set_static};
use crate::lua_api::state_types::DEFAULT_REALM_NAME;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const GLOBALS: &[(&str, rilua::RustFn)] = &[
    ("GetCharacterInfo", get_character_info),
    ("DeleteCharacter", delete_character),
    ("IsCharacterSelfFound", is_character_self_found),
    ("CanCreateCharacter", can_create_character),
    ("GetSoMNotificationEnabled", get_som_notification_enabled),
    ("IsNameReservationOnly", is_name_reservation_only),
    ("ClearOutage", clear_outage),
    ("GetCharacterSelectFacing", get_character_select_facing),
    ("SetCharacterSelectFacing", set_character_select_facing),
    (
        "SetCharacterSelectUIVisibilityState",
        set_character_select_ui_visibility,
    ),
];

/// Connection and list queries. They replace bootstrap defaults that game code
/// may also read, so world entry does not remove them.
const CONNECTION_GLOBALS: &[(&str, rilua::RustFn)] = &[
    ("IsConnectedToServer", is_connected_to_server),
    ("GetServerName", get_server_name),
    ("GetPlayersOnServer", get_players_on_server),
    ("GetCharacterListUpdate", get_character_list_update),
    (
        "IsCharacterListUpdateRequested",
        is_character_list_update_pending,
    ),
    (
        "IsCharacterListUpdatePending",
        is_character_list_update_pending,
    ),
];

const LIST_EVENT: &str = "CHARACTER_LIST_UPDATE";

pub(crate) fn update_registration(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    if is_glue {
        for &(name, function) in GLOBALS.iter().chain(CONNECTION_GLOBALS) {
            table_set_rust_fn_static(state, state.global, name, function)?;
        }
    } else {
        for &(name, _) in GLOBALS {
            table_set_static(state, Val::Table(state.global), name, Val::Nil);
        }
    }
    update_vas_lock_registration(state, is_glue)?;
    if is_glue {
        super::glue_select_character::register(state)?;
    } else {
        table_set_static(state, Val::Table(state.global), "SelectCharacter", Val::Nil);
    }
    // These publish or remove their members according to the current screen.
    super::glue_enter_world::register(state)?;
    super::glue_save_character_order::register(state)?;
    super::glue_background::register_background_only(state)
}

/// The character lists of the Classic and Mainline glue screens call this global.
pub(crate) fn update_vas_lock_registration(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    const NAME: &str = "IsCharacterVASLocked";
    if is_glue {
        return table_set_rust_fn_static(state, state.global, NAME, is_character_vas_locked);
    }
    table_set_static(state, Val::Table(state.global), NAME, Val::Nil);
    Ok(())
}

/// Zero-based roster position named by the one-based first argument.
fn roster_index(state: &LuaState) -> Option<usize> {
    match stack_val(state, 1) {
        Val::Num(number) if number >= 1.0 => Some(number as usize - 1),
        _ => None,
    }
}

fn record_at(sim: &SimState, index: usize) -> Option<CharacterRecord> {
    slots_for_sim(sim)
        .get(index)
        .and_then(|slot| slot.resolved_record())
        .cloned()
}

/// The values of one list row that come from the character record.
struct CharacterRow {
    name: String,
    race: String,
    race_file: &'static str,
    class: String,
    class_file: &'static str,
    class_id: i32,
    level: i32,
    zone: String,
    female: bool,
    guid: String,
}

/// Host records name their race; only simulator-created ones carry its ID.
fn character_row(sim: &SimState, record: CharacterRecord) -> CharacterRow {
    let account = record.account;
    let female = sim
        .classic_creation
        .female_guids
        .contains(&account.wow_account_guid);
    let race = classic_glue::race_by_name(&account.race_name);
    let class = u32::try_from(account.class_id)
        .ok()
        .and_then(classic_glue::class);
    CharacterRow {
        race: race.map_or(account.race_name, |race| {
            let name = if female { race.name_female } else { race.name };
            name.to_string()
        }),
        race_file: race.map_or("", |race| race.file),
        class: account.class_name,
        class_file: class.map_or("", |class| class.file),
        class_id: account.class_id,
        level: account.character_level,
        zone: account.area_name,
        name: account.character_name,
        guid: account.wow_account_guid,
        female,
    }
}

fn push_string(state: &mut LuaState, text: &str) {
    let value = create_string(state, text);
    state.push(value);
}

fn push_repeated(state: &mut LuaState, value: Val, count: usize) {
    for _ in 0..count {
        state.push(value);
    }
}

/// Returns 1-10: identity, class, level, zone, sex and ghost state.
fn push_identity(state: &mut LuaState, row: &CharacterRow) {
    push_string(state, &row.name);
    push_string(state, &row.race);
    push_string(state, row.race_file);
    push_string(state, &row.class);
    push_string(state, row.class_file);
    state.push(Val::Num(f64::from(row.class_id)));
    state.push(Val::Num(f64::from(row.level)));
    push_string(state, &row.zone);
    state.push(Val::Num(f64::from(u8::from(row.female))));
    state.push(Val::Bool(false));
}

/// Returns 11-35: GUID, gender and service states, none of which is active.
fn push_services(state: &mut LuaState, row: &CharacterRow) {
    // 11-14: paid customization, race, faction and race change disabled.
    push_repeated(state, Val::Bool(false), 4);
    push_string(state, &row.guid);
    // 16-17: professions.
    push_repeated(state, Val::Nil, 2);
    state.push(Val::Num(f64::from(u8::from(row.female))));
    // 19-25: boost, rename, lock, trial and VAS states.
    push_repeated(state, Val::Bool(false), 7);
    // 26-27: last login build.
    push_repeated(state, Val::Nil, 2);
    // 28: expansion trial character.
    state.push(Val::Bool(false));
    push_repeated(state, Val::Nil, 6);
    // 35: locked by other characters.
    state.push(Val::Bool(false));
}

fn get_character_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = roster_index(state) else {
        return Ok(0);
    };
    let row = {
        let sim = borrow_state(state)?;
        record_at(&sim, index).map(|record| character_row(&sim, record))
    };
    let Some(row) = row else {
        return Ok(0);
    };
    push_identity(state, &row);
    push_services(state, &row);
    Ok(35)
}

/// Remove the character; `false` when the roster has none at `index`.
fn remove_character(sim: &mut SimState, index: usize) -> bool {
    let Some(record) = record_at(sim, index) else {
        return false;
    };
    let guid = record.account.wow_account_guid;
    let roster = edit_roster(sim);
    roster.remove(index);
    let count = roster.len();
    sim.classic_creation.female_guids.remove(&guid);
    sim.classic_creation.self_found_guids.remove(&guid);
    let last = count as i64 - 1;
    sim.glue_login.selected_character_index = sim.glue_login.selected_character_index.min(last);
    true
}

/// The result comes first, then the deletion's own list retrieval (VERIFIED
/// Mists). No roster state refuses a deletion, so no error result is sent.
fn delete_character(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = roster_index(state) else {
        return Ok(0);
    };
    let removed = remove_character(&mut *borrow_state_mut(state)?, index);
    if removed {
        let result = vec![EventArg::Bool(true), EventArg::Nil];
        classic_glue::defer(state, "CHARACTER_DELETION_RESULT", result)?;
        request_character_list(state)?;
    }
    Ok(0)
}

/// The roster is local, so the whole retrieval arrives on the next timer pass,
/// in the native order (VERIFIED Mists, INFERRED Era and Anniversary).
fn request_character_list(state: &mut LuaState) -> LuaResult<()> {
    let count = slots_for_sim(&*borrow_state(state)?).len();
    classic_glue::defer(state, "CHARACTER_LIST_RETRIEVING", Vec::new())?;
    let selected = vec![EventArg::SelectedCharacter];
    classic_glue::defer(state, "UPDATE_SELECTED_CHARACTER", selected)?;
    let count = vec![EventArg::Number(count as f64)];
    classic_glue::defer(state, LIST_EVENT, count)?;
    let succeeded = vec![EventArg::Bool(true)];
    classic_glue::defer(state, "CHARACTER_LIST_RETRIEVAL_RESULT", succeeded)
}

fn get_character_list_update(state: &mut LuaState) -> LuaResult<u32> {
    // Startup also requests the list on the login screen, where none arrives.
    if crate::c_api::c_login::is_connected_to_wow(state)? {
        request_character_list(state)?;
    }
    Ok(0)
}

fn is_character_list_update_pending(state: &mut LuaState) -> LuaResult<u32> {
    let pending = borrow_state(state)?
        .classic_creation
        .has_queued_event(LIST_EVENT);
    state.push(Val::Bool(pending));
    Ok(1)
}

fn is_connected_to_server(state: &mut LuaState) -> LuaResult<u32> {
    let connected = crate::c_api::c_login::is_connected_to_wow(state)?;
    state.push(Val::Bool(connected));
    Ok(1)
}

/// The simulator's one realm, with neither PvP nor RP rules.
fn get_server_name(state: &mut LuaState) -> LuaResult<u32> {
    push_string(state, DEFAULT_REALM_NAME);
    push_repeated(state, Val::Bool(false), 2);
    Ok(3)
}

/// The simulator has no server population, so the faction counts stay hidden.
fn get_players_on_server(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    push_repeated(state, Val::Num(0.0), 2);
    Ok(3)
}

/// The server sends the limit, so nothing can be created without a connection.
fn can_create_character(state: &mut LuaState) -> LuaResult<u32> {
    let connected = crate::c_api::c_login::is_connected_to_wow(state)?;
    let count = character_count(&*borrow_state(state)?);
    let allowed = connected && count < classic_glue::server_character_limit();
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn is_character_self_found(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = roster_index(state) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let found = {
        let sim = borrow_state(state)?;
        record_at(&sim, index).is_some_and(|record| {
            let guid = &record.account.wow_account_guid;
            sim.classic_creation.self_found_guids.contains(guid)
        })
    };
    state.push(Val::Bool(found));
    Ok(1)
}

/// The simulator has no value-added services, so no character is locked by one.
fn is_character_vas_locked(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// The simulator has no name-reservation realm.
fn is_name_reservation_only(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// The server enables the Season of Mastery notice; the simulator's realm has
/// no season. A successful list retrieval asks for it.
fn get_som_notification_enabled(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// The simulator has no server, so there is no outage notice to clear.
fn clear_outage(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// Permanent gap: only the 3D scene reads the hidden-UI state, and the
/// simulator renders none.
fn set_character_select_ui_visibility(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn get_character_select_facing(state: &mut LuaState) -> LuaResult<u32> {
    let facing = borrow_state(state)?.classic_creation.select_facing;
    state.push(Val::Num(facing));
    Ok(1)
}

fn set_character_select_facing(state: &mut LuaState) -> LuaResult<u32> {
    if let Val::Num(facing) = stack_val(state, 1) {
        borrow_state_mut(state)?.classic_creation.select_facing = facing;
    }
    Ok(0)
}
