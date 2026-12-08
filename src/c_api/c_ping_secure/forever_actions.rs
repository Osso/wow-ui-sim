//! Forever 70707 PingManagerSecureDocumentation.lua:65,81,97.
//! INFERRED: the host supplies action readiness observations by kind and ID.
//! The existing ping eligibility, result projection, and submission lifecycle apply.
use super::eligibility::{check_eligibility, record_submission};
use super::sends::{FAILED_GENERIC, SendResult, push_result};
use crate::lua_api::globals::real::protected_globals::refuse_tainted_caller;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, runtime_error};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ActionKind {
    Item,
    Spell,
    Category,
}

#[derive(Default, Debug)]
pub struct ActionObservations(HashMap<(ActionKind, u32), u8>);

// PingConstantsDocumentation.lua:56–64.
const ACTION_READY: u8 = 6;
const ACTION_NOT_READY: u8 = 9;
const FAILED_UNSPECIFIED: u8 = 7;

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table, "SendPlayerItemPing", send_item)?;
    table_set_rust_fn_static(state, table, "SendPlayerSpellPing", send_spell)?;
    table_set_rust_fn_static(state, table, "SendPlayerSpellCategoryPing", send_category)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetPingActionObservation", supply_action)
}

fn supply_action(state: &mut LuaState) -> LuaResult<u32> {
    let kind = match String::from_stack(state, 1)?.as_str() {
        "itemID" => ActionKind::Item,
        "spellID" => ActionKind::Spell,
        "spellCategoryID" => ActionKind::Category,
        _ => return Err(runtime_error("expected a player ping action kind")),
    };
    let id = u32::from_stack(state, 2)?;
    let subject = u32::from_stack(state, 3)?;
    if id == 0 || !(u32::from(ACTION_READY)..=u32::from(ACTION_NOT_READY)).contains(&subject) {
        return Err(runtime_error(
            "expected positive ID and action ping subject",
        ));
    }
    borrow_state_mut(state)?
        .ping_action_observations
        .0
        .insert((kind, id), subject as u8);
    Ok(0)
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
