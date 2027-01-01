//! State supplied by the simulator for addon restriction queries.

use crate::client_profile::ACTIVE;
use crate::lua_api::frame::methods::methods_helpers::{
    can_change_protected_state_for, emit_addon_action_blocked,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, native_frame_id_from_val, table_get,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use sim_base::c_api::restricted_actions::ACTIVE_STATE;
use sim_base::c_api::restricted_actions::CHAT;
use sim_base::c_api::restricted_actions::set_map_condition;
pub(crate) use sim_base::c_api::restricted_actions::set_restriction;
pub(crate) use sim_base::c_api::restricted_actions::supported;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    if !supported() {
        return Ok(());
    }
    let enums = super::ensure_enum_table(state);
    let types = table_get(state, enums, "AddOnRestrictionType");
    super::set_namespace_member(state, types, "Chat", Val::Num(5.0))?;
    let metadata = table_get(state, enums, "AddOnRestrictionTypeMeta");
    super::set_namespace_member(state, metadata, "MaxValue", Val::Num(5.0))?;
    super::set_namespace_member(state, metadata, "NumValues", Val::Num(6.0))?;
    let namespace = super::ensure_namespace(state, "C_RestrictedActions")?;
    register_protected_check(state, namespace)?;
    if ACTIVE.shares_retail_12_api() {
        // RestrictedActionsDocumentation.lua:45 (Retail, Forever).
        table_set_rust_fn_static(state, namespace, "InCombatLockdown", in_combat_lockdown)?;
    }
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAddOnRestrictionState",
        restriction_state,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsAddOnRestrictionActive",
        restriction_active,
    )
}

fn register_protected_check(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // RestrictedActionsDocumentation.lua:11–25 of every client that has the namespace.
    table_set_rust_fn_static(
        state,
        namespace,
        "CheckAllowProtectedFunctions",
        check_allow_protected_functions,
    )
}

fn in_combat_lockdown(state: &mut LuaState) -> LuaResult<u32> {
    let locked = borrow_state(state)?.in_combat_lockdown();
    state.push(Val::Bool(locked));
    Ok(1)
}

fn check_allow_protected_functions(state: &mut LuaState) -> LuaResult<u32> {
    let object = native_frame_id_from_val(state, stack_val(state, 1))
        .ok_or_else(|| rilua::runtime_error("CheckAllowProtectedFunctions: expected a frame"))?;
    let silent = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
    // INFERRED: use the same policy and reporting as protected frame mutations.
    let allowed = can_change_protected_state_for(state, object);
    if !allowed && !silent {
        emit_addon_action_blocked(state, object, "CheckAllowProtectedFunctions");
    }
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn restriction_type(state: &mut LuaState) -> LuaResult<usize> {
    let value = f64::from_stack(state, 1)?;
    if value.fract() != 0.0 || !(0.0..=5.0).contains(&value) {
        return Err(rilua::runtime_error(
            "expected an addon restriction type from 0 to 5",
        ));
    }
    Ok(value as usize)
}

fn restriction_state(state: &mut LuaState) -> LuaResult<u32> {
    let kind = restriction_type(state)?;
    let value = borrow_state(state)?.restricted_actions[kind];
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn restriction_active(state: &mut LuaState) -> LuaResult<u32> {
    let kind = restriction_type(state)?;
    let active = {
        let sim = borrow_state(state)?;
        // Documented: always false during ADDON_RESTRICTION_STATE_CHANGED dispatch.
        !sim.restricted_actions_dispatching && sim.restricted_actions[kind] == ACTIVE_STATE
    };
    state.push(Val::Bool(active));
    Ok(1)
}

pub fn set_supplied_restriction(state: &mut LuaState) -> LuaResult<u32> {
    let kind = restriction_type(state)?;
    if kind == 0 || kind == CHAT {
        return Err(rilua::runtime_error(
            "restriction follows its supplied context",
        ));
    }
    let active = bool::from_stack(state, 2)?;
    set_restriction(state, kind, active)?;
    Ok(0)
}

/// Supply the native inputs whose server-side producers are not modeled.
pub fn set_supplied_context(state: &mut LuaState) -> LuaResult<u32> {
    let encounter_status = bool::from_stack(state, 1)?;
    let encounter_count = u32::from_stack(state, 2)?;
    let pvp_state = u32::from_stack(state, 3)?;
    let map_classification = u32::from_stack(state, 4)?;
    let map_flags = u32::from_stack(state, 5)?;
    let chat_client_flag = bool::from_stack(state, 6)?;
    let map_matches = map_classification != 0 && map_flags & 512 == 0;
    borrow_state_mut(state)?.restriction_chat_client_flag = chat_client_flag;
    set_restriction(state, 1, encounter_status || encounter_count > 0)?;
    set_restriction(state, 3, (1..=4).contains(&pvp_state))?;
    set_map_condition(state, map_matches)?;
    Ok(0)
}
