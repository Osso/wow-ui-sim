//! PTR70668 GetState projection from R44-Q17 (lt-a667 ANSWER 51).

use super::LoginState;
use crate::lua_api::methods::{borrow_state, create_table, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub use sim_base::c_api::c_login::ptr_state::PtrConnectionState;

/// The offline login replaces the connection of the host; its product gates stay.
fn connection_input(login: &LoginState) -> PtrConnectionState {
    let host = login.ptr_connection.clone();
    if !login.holds_connection_state() {
        return host;
    }
    PtrConnectionState {
        aurora_state: login.aurora_state,
        connected_to_wow: login.connected_to_wow,
        realm_list_present: login.realm_list_available,
        realm_list_available: login.realm_list_available,
        ..host
    }
}

pub fn get_state(state: &mut LuaState) -> LuaResult<u32> {
    let (input, has_selected_preset) = {
        let sim = borrow_state(state)?;
        (
            connection_input(&sim.glue_login),
            crate::c_api::experience_preset::has_selected(&sim.cvars)?,
        )
    };
    let super_district = input.super_district_enabled && input.super_district_choice_pending;
    let connection = if input.connection_object_needs_connect || input.pending_connect {
        2
    } else if input.wow_queue {
        3
    } else {
        1
    };
    let result = create_table(state);
    for (key, value) in [
        (
            "auroraState",
            Val::Num(f64::from(if input.connected_to_wow {
                1
            } else {
                input.aurora_state
            })),
        ),
        ("connectedToWoW", Val::Bool(input.connected_to_wow)),
        ("wowConnectionState", Val::Num(f64::from(connection))),
        (
            "hasRealmList",
            Val::Bool(input.realm_list_present && input.realm_list_available),
        ),
        (
            "waitingForRealmList",
            Val::Bool(input.waiting_for_realm_list && !super_district),
        ),
        (
            "waitingForRuleSets",
            Val::Bool(input.rule_sets_enabled && input.waiting_for_rule_sets),
        ),
        ("superDistrictChoicePending", Val::Bool(super_district)),
        (
            "keepingCharacterListOnRealmJoin",
            Val::Bool(input.keeping_character_list_on_realm_join),
        ),
        (
            "hasSelectedExperiencePreset",
            Val::Bool(has_selected_preset),
        ),
    ] {
        table_set(state, result, key, value);
    }
    state.push(result);
    Ok(1)
}
