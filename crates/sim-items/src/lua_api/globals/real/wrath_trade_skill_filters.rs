//! Native 12340 answers of the trade skill filters before a profession window
//! was opened; `classic_trade_skill_filters` owns the globals.
use crate::lua_api::globals::real::wrath_spellbook::numeric_argument;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

// Fresh native catalog counters/eligible slots are zero; filter masks are FFFFFFFF.
// Neither native catalog getter checks window-open
// state; the modeled catalog survives CloseTradeSkill.
pub(crate) fn empty_catalog(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub(crate) fn subclass_filter(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_filter_index(state, "Usage: GetTradeSkillSubClassFilter(index)")?;
    if index >= 0 {
        return Err(runtime_error(
            "Bad sub class in GetTradeSkillSubClassFilter",
        ));
    }
    // With no subclass records, all current relevant bits are vacuously set.
    push_filter_result(state, true)
}

pub(crate) fn inventory_filter(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_filter_index(state, "Usage: GetTradeSkillInvSlotFilter(index)")?;
    let mask = borrow_state(state)?
        .wrath_legacy
        .trade_skill_filters
        .inventory_mask;
    let all_slots = mask == u32::MAX;
    if index < 0 {
        return push_filter_result(state, all_slots);
    }
    if all_slots {
        // Native sentinel exits before validating the individual ordinal.
        return push_filter_result(state, false);
    }
    Err(runtime_error("Bad inv type in GetTradeSkillInvSlotFilter"))
}

fn read_filter_index(state: &LuaState, usage: &str) -> LuaResult<i64> {
    let value = numeric_argument(state, 1).ok_or_else(|| plain_usage_error(state, usage))?;
    Ok(i64::from(value as i32) - 1)
}

fn push_filter_result(state: &mut LuaState, checked: bool) -> LuaResult<u32> {
    state.push(if checked { Val::Num(1.0) } else { Val::Nil });
    Ok(1)
}

pub(crate) fn reset_subclass(state: &mut LuaState) -> LuaResult<u32> {
    validate_reset(
        state,
        "Usage: SetTradeSkillSubClassFilter(index [, on\\off, exclusive])",
        "Bad sub class in SetTradeSkillSubClassFilter",
    )?;
    {
        let mut sim = borrow_state_mut(state)?;
        let filters = &mut sim.wrath_legacy.trade_skill_filters;
        filters.subclass_mask = u32::MAX;
        filters.selected_subclass = u32::MAX;
        // SetInvTypeFilter(1) rebuilds the list; it does not assign inventory_mask.
    }
    fire_named_event_state(state, "TRADE_SKILL_UPDATE", &[]);
    Ok(0)
}

pub(crate) fn reset_inventory(state: &mut LuaState) -> LuaResult<u32> {
    validate_reset(
        state,
        "Usage: SetTradeSkillInvSlotFilter(index [, on\\off, exclusive])",
        "Bad inv slot in SetTradeSkillInvSlotFilter",
    )?;
    borrow_state_mut(state)?
        .wrath_legacy
        .trade_skill_filters
        .inventory_mask = u32::MAX;
    fire_named_event_state(state, "TRADE_SKILL_UPDATE", &[]);
    Ok(0)
}

fn validate_reset(state: &LuaState, usage: &str, bad_ordinal: &str) -> LuaResult<()> {
    if !matches!(stack_val(state, 1), Val::Str(_) | Val::Num(_)) {
        return Err(plain_usage_error(state, usage));
    }
    // lua_tonumber maps nonnumeric strings to zero, so they reset too.
    let ordinal = numeric_argument(state, 1).unwrap_or(0.0) as i32;
    if ordinal > 0 {
        return Err(runtime_error(bad_ordinal));
    }
    Ok(())
}
