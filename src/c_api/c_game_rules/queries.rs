//! Lua argument and result handling for C_GameRules.

use super::{read_rule_key, uses_numeric_rule_activation};
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn is_game_rule_active(state: &mut LuaState) -> LuaResult<u32> {
    let active = match read_rule_key(state) {
        Some(key) => borrow_state(state)?
            .game_rules
            .rule_is_active(&key, uses_numeric_rule_activation()),
        None => false,
    };
    state.push(Val::Bool(active));
    Ok(1)
}

pub(super) fn get_game_rule_as_float(state: &mut LuaState) -> LuaResult<u32> {
    // Optional second arg is a fixed-point decimal-shift count: `shift = 2`
    // divides the stored integer by 100 (e.g. 125 → 1.25). Matches
    // Blizzard's `GetGameRuleAsFloat(ruleID, decimalPlaces)` contract.
    let shift = Option::<f64>::from_stack(state, 2)?.unwrap_or(0.0) as i32;
    let value = match read_rule_key(state) {
        Some(key) => borrow_state(state)?
            .game_rules
            .rules
            .get(&key)
            .map_or(0.0, |rule| rule.shifted_float(shift)),
        None => 0.0,
    };
    state.push(Val::Num(value));
    Ok(1)
}

pub(super) fn get_game_rule_as_int(state: &mut LuaState) -> LuaResult<u32> {
    let value = match read_rule_key(state) {
        Some(key) => borrow_state(state)?
            .game_rules
            .rules
            .get(&key)
            .map(|r| r.as_int)
            .unwrap_or(0),
        None => 0,
    };
    state.push(Val::Num(value as f64));
    Ok(1)
}

pub(super) fn get_game_rule_as_string(state: &mut LuaState) -> LuaResult<u32> {
    let value = match read_rule_key(state) {
        Some(key) => borrow_state(state)?
            .game_rules
            .rules
            .get(&key)
            .map(|r| r.as_string.clone())
            .unwrap_or_default(),
        None => String::new(),
    };
    let val = create_string(state, &value);
    state.push(val);
    Ok(1)
}

pub(super) fn is_plunderstorm(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.game_rules.is_plunderstorm();
    state.push(Val::Bool(active));
    Ok(1)
}

pub(super) fn get_active_game_mode(state: &mut LuaState) -> LuaResult<u32> {
    let mode = borrow_state(state)?.game_rules.active_game_mode;
    state.push(Val::Num(mode as f64));
    Ok(1)
}

pub(super) fn get_game_mode_glue_screen_name(state: &mut LuaState) -> LuaResult<u32> {
    if crate::c_api::game_mode_display::modern_profile() {
        return crate::c_api::game_mode_display::glue_screen(state);
    }
    let name = borrow_state(state)?.game_rules.glue_screen_name.clone();
    let val = create_string(state, &name);
    state.push(val);
    Ok(1)
}

pub(super) fn get_num_displayed_game_modes(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(1.0));
    Ok(1)
}

pub(super) fn get_displayed_game_mode_record_id_at_index(state: &mut LuaState) -> LuaResult<u32> {
    let _ = i32::from_stack(state, 1)?;
    state.push(Val::Num(1.0));
    Ok(1)
}

pub(super) fn does_game_mode_have_promo(state: &mut LuaState) -> LuaResult<u32> {
    let _ = i32::from_stack(state, 1)?;
    state.push(Val::Bool(false));
    Ok(1)
}

pub(super) fn is_game_mode_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let _ = i32::from_stack(state, 1)?;
    state.push(Val::Bool(true));
    Ok(1)
}

pub(super) fn is_wowhack(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.game_rules.is_wowhack();
    state.push(Val::Bool(active));
    Ok(1)
}

pub(super) fn get_current_event_realm_queues(state: &mut LuaState) -> LuaResult<u32> {
    let queues = borrow_state(state)?.game_rules.event_realm_queues;
    state.push(Val::Num(f64::from(queues)));
    Ok(1)
}

/// The by-ID compatibility endpoint still returns nil; the current-record
/// endpoint uses the host-supplied display rows.
pub(super) fn get_game_mode_display_info_by_record_id(state: &mut LuaState) -> LuaResult<u32> {
    let _ = i32::from_stack(state, 1)?;
    state.push(Val::Nil);
    Ok(1)
}
