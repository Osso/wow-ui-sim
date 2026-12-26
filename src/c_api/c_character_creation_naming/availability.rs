//! `RequestCheckNameAvailability` and its later result event (answer 278).
//! The simulated server knows only the characters of its own roster.

use super::string_argument;
use crate::c_api::c_edit_mode_cache::game_rule_14_active;
use crate::c_api::c_login::character_roster::{name_in_use, slots_for_sim};
use crate::c_api::c_login::is_connected_to_wow;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state_mut, create_string_bytes, create_string_static};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::timer_layout::defer_rust_event;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) const MEMBER: &str = "RequestCheckNameAvailability";
const EVENT: &str = "CHECK_CHARACTER_NAME_AVAILABILITY_RESULT";

pub(super) fn request_check_name_availability(state: &mut LuaState) -> LuaResult<u32> {
    let name = requested_name(state)?;
    // Nothing is sent without a connection or under game rule 14.
    if !is_connected_to_wow(state)? || game_rule_14_active(state) {
        return Ok(0);
    }
    borrow_state_mut(state)?.character_create_name_check = Some(name);
    defer_rust_event(state, deliver_result, "character name availability")?;
    Ok(0)
}

/// PTR and Forever require a surname too; the request does not use it.
fn requested_name(state: &LuaState) -> LuaResult<Vec<u8>> {
    let usage = if ACTIVE == ClientProfile::Retail {
        "Usage: C_CharacterCreation.RequestCheckNameAvailability(name)"
    } else {
        "Usage: C_CharacterCreation.RequestCheckNameAvailability(name, surname)"
    };
    let name = string_argument(state, 1, MEMBER, usage)?;
    if ACTIVE != ClientProfile::Retail {
        string_argument(state, 2, MEMBER, usage)?;
    }
    Ok(name)
}

/// The first delivery takes the newest request; a replaced one gives no event.
fn deliver_result(state: &mut LuaState) -> LuaResult<u32> {
    let Some((name, taken)) = take_request(state)? else {
        return Ok(0);
    };
    let reason = if taken {
        "CHAR_CREATE_NAME_IN_USE"
    } else {
        "CHAR_NAME_SUCCESS"
    };
    let arguments = [
        Val::Bool(!taken),
        create_string_bytes(state, &name),
        create_string_static(state, reason),
    ];
    fire_named_event_state(state, EVENT, &arguments);
    Ok(0)
}

fn take_request(state: &mut LuaState) -> LuaResult<Option<(Vec<u8>, bool)>> {
    let mut sim = borrow_state_mut(state)?;
    let Some(name) = sim.character_create_name_check.take() else {
        return Ok(None);
    };
    let taken = name_in_use(&slots_for_sim(&sim), &String::from_utf8_lossy(&name));
    Ok(Some((name, taken)))
}
