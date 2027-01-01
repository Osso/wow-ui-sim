//! Forever 70707 PingManagerSecureDocumentation.lua:65,81,97.
//! INFERRED: the host supplies action readiness observations by kind and ID.
//! The existing ping eligibility, result projection, and submission lifecycle apply.
use super::eligibility::{check_eligibility, record_submission};
use super::sends::{FAILED_GENERIC, SendResult, push_result};
use crate::lua_api::globals::real::protected_globals::refuse_tainted_caller;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use sim_base::c_api::c_ping_secure::forever_actions::ActionKind;
use sim_combat::c_api::c_ping_secure::forever_actions::FAILED_UNSPECIFIED;
pub(crate) use sim_combat::c_api::c_ping_secure::forever_actions::register_admin;

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table, "SendPlayerItemPing", send_item)?;
    table_set_rust_fn_static(state, table, "SendPlayerSpellPing", send_spell)?;
    table_set_rust_fn_static(state, table, "SendPlayerSpellCategoryPing", send_category)
}

fn send_item(state: &mut LuaState) -> LuaResult<u32> {
    send_action(state, ActionKind::Item)
}
fn send_spell(state: &mut LuaState) -> LuaResult<u32> {
    send_action(state, ActionKind::Spell)
}
fn send_category(state: &mut LuaState) -> LuaResult<u32> {
    send_action(state, ActionKind::Category)
}

fn send_action(state: &mut LuaState, kind: ActionKind) -> LuaResult<u32> {
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let id = u32::from_stack(state, 1)?;
    if let Some(refusal) = check_eligibility(state)? {
        return push_result(state, SendResult::failed(refusal));
    }
    if id == 0 {
        return push_result(state, SendResult::failed(FAILED_UNSPECIFIED));
    }
    let subject = borrow_state(state)?
        .ping_action_observations
        .0
        .get(&(kind, id))
        .copied();
    let result = match subject {
        Some(subject) => {
            record_submission(state)?;
            SendResult::sent(subject)
        }
        None => SendResult::failed(FAILED_GENERIC),
    };
    push_result(state, result)
}
