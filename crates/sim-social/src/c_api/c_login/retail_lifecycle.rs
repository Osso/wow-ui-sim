//! Retail Glue login teardown and character-list completion state (R88aa).

use super::character_roster::slots_for_sim;
use super::{LAST_CHARACTER_GUID, LIST_STEP, is_connected_to_wow};
use crate::c_api::c_character_creation::classic_glue::{EventArg, LIST_EVENT, defer};
use crate::c_api::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, table_set_static};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub(super) use sim_base::c_api::c_login::retail_lifecycle::LIST_RESULT_EVENT;
pub(super) use sim_base::c_api::c_login::retail_lifecycle::mark_character_list_pending;
pub(super) use sim_base::c_api::c_login::retail_lifecycle::send_character_list_request;

pub fn update_screen_registration(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    let namespace = match LuaApiMut::get_global_val(state, "C_Login") {
        Val::Table(namespace) => namespace,
        _ => ensure_namespace(state, "C_Login")?,
    };
    if is_glue {
        table_set_rust_fn_static(
            state,
            namespace,
            "DisconnectFromServer",
            disconnect_from_server,
        )?;
    } else {
        table_set_static(
            state,
            Val::Table(namespace),
            "DisconnectFromServer",
            Val::Nil,
        );
    }
    update_list_query_registration(state, is_glue)
}

/// Glue global of Retail, PTR, Forever and Mists (VERIFIED, answer 370).
/// INFERRED for Era and Anniversary, which call it from the same Classic file.
pub fn update_list_query_registration(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    const GLOBALS: [(&str, rilua::RustFn); 2] = [
        (
            "IsCharacterListUpdatePending",
            is_character_list_update_pending,
        ),
        ("GetCharacterListUpdate", get_character_list_update),
    ];
    for (name, function) in GLOBALS {
        if is_glue {
            LuaApiMut::register_function(state, name, function)?;
        } else {
            LuaApiMut::set_global_val(state, name, Val::Nil)?;
        }
    }
    // PTR and Forever only (VERIFIED, answer 465).
    if is_glue && matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        LuaApiMut::register_function(state, "IsRetrievingCharacters", is_retrieving_characters)
    } else {
        LuaApiMut::set_global_val(state, "IsRetrievingCharacters", Val::Nil)
    }
}

fn get_character_list_update(state: &mut LuaState) -> LuaResult<u32> {
    let login_retrieves_list = {
        let mut sim = borrow_state_mut(state)?;
        mark_character_list_pending(&mut sim.glue_login);
        sim.glue_login.pending_step == LIST_STEP
    };
    // Startup also requests the list on the login screen, where none arrives.
    // A login that already retrieves the list answers the request too (INFERRED).
    if is_connected_to_wow(state)? && !login_retrieves_list {
        request_character_list(state)?;
    }
    Ok(0)
}

/// The roster is local, so the whole retrieval arrives on the next timer pass,
/// in the native order of a Mists deletion (VERIFIED, answer 167). INFERRED for
/// a request and for the other clients.
pub(crate) fn request_character_list(state: &mut LuaState) -> LuaResult<()> {
    let count = slots_for_sim(&*borrow_state(state)?).len();
    select_last_played(&mut *borrow_state_mut(state)?);
    send_character_list_request(&mut borrow_state_mut(state)?.glue_login);
    defer(state, "CHARACTER_LIST_RETRIEVING", Vec::new())?;
    let selected = vec![EventArg::SelectedCharacter];
    defer(state, "UPDATE_SELECTED_CHARACTER", selected)?;
    defer(state, LIST_EVENT, vec![EventArg::Number(count as f64)])?;
    let succeeded = vec![EventArg::Bool(true)];
    defer(state, LIST_RESULT_EVENT, succeeded)
}

/// VERIFIED Mists, INFERRED Era and Anniversary (answer 641): the list starts at the character of
/// this setting. The stock list of the other clients reads the `lastCharacterIndex` setting.
fn select_last_played(sim: &mut SimState) {
    if !ACTIVE.has_classic_glue() || sim.glue_login.selected_character_index >= 0 {
        return;
    }
    let Some(guid) = sim.cvars.get(LAST_CHARACTER_GUID) else {
        return;
    };
    let mut slots = sim.glue_login.characters.iter();
    if let Some(row) = slots.position(|slot| slot.character_id == guid) {
        sim.glue_login.selected_character_index = row as i64;
    }
}

fn is_retrieving_characters(state: &mut LuaState) -> LuaResult<u32> {
    let requested = borrow_state(state)?
        .glue_login
        .retail_glue
        .character_list_requested;
    state.push(Val::Bool(requested));
    Ok(1)
}

fn is_character_list_update_pending(state: &mut LuaState) -> LuaResult<u32> {
    let pending = borrow_state(state)?
        .glue_login
        .retail_glue
        .character_list_completion_state
        == 0;
    state.push(Val::Bool(pending));
    Ok(1)
}

fn disconnect_from_server(state: &mut LuaState) -> LuaResult<u32> {
    let notify_launcher = clear_login_state(state)?;
    fire_named_event_state(state, "AUTO_REALM_SWAP", &[Val::Bool(false)]);
    if notify_launcher {
        fire_named_event_state(state, "LAUNCHER_LOGIN_STATUS_CHANGED", &[]);
    }
    fire_named_event_state(state, "LOGIN_STATE_CHANGED", &[]);
    Ok(0)
}

fn clear_login_state(state: &mut LuaState) -> LuaResult<bool> {
    let login = &mut borrow_state_mut(state)?.glue_login;
    if login.connected_to_wow || login.pending_step != 0 {
        login.pending_step = 0;
    }
    login.aurora_state = 1;
    login.realm_list_available = false;
    login.received_connection_info = Default::default();
    login.connected_to_wow = false;
    if login.retail_glue.login_error.is_some() {
        login.retail_glue.login_error = None;
    }
    // Direct-screen sessions must use this cleared model in later GetState calls.
    login.retail_glue.disconnect_state_is_authoritative = true;
    let notify_launcher = !login.retail_glue.login_cancellation_recorded;
    login.retail_glue.login_cancellation_recorded = true;
    Ok(notify_launcher)
}
