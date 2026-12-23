//! Lua argument and result handling for C_GameRules.

use super::{read_rule_id, read_rule_key};
use crate::c_api::helpers::bad_argument;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_game_rules::GameRuleKey;

const ACTIVE_USAGE: &str = "Usage: local isActive = C_GameRules.IsGameRuleActive(gameRule)";
const FLOAT_FUNCTION: &str = "GetGameRuleAsFloat";
const FLOAT_USAGE: &str =
    "Usage: local value = C_GameRules.GetGameRuleAsFloat(gameRule [, decimalPlaces])";

/// Retail and Forever raise for a value that is no accepted rule id. The other clients keep
/// the lookup by name and read an unknown rule as missing; their errors are UNKNOWN.
///
/// Forever also raises for nil (VERIFIED item 73, addendum). The model reads nil as a missing
/// rule there, because its `Enum.GameRule` lacks `TrackAchievementsDisabled`, which the vendor
/// achievement UI passes. Remove this exception when the Forever id is known.
fn read_queried_rule(
    state: &mut LuaState,
    function: &str,
    usage: &str,
) -> LuaResult<Option<GameRuleKey>> {
    match ACTIVE {
        ClientProfile::WowForever if stack_val(state, 1) == Val::Nil => Ok(None),
        ClientProfile::Retail | ClientProfile::WowForever => {
            read_rule_id(state, function, usage).map(Some)
        }
        _ => Ok(read_rule_key(state)),
    }
}

pub(super) fn is_game_rule_active(state: &mut LuaState) -> LuaResult<u32> {
    let key = read_queried_rule(state, "IsGameRuleActive", ACTIVE_USAGE)?;
    let active = {
        let sim = borrow_state(state)?;
        key.is_some_and(|key| sim.game_rules.rule_is_active(&key))
    };
    state.push(Val::Bool(active));
    Ok(1)
}

pub(super) fn get_game_rule_as_float(state: &mut LuaState) -> LuaResult<u32> {
    let key = read_queried_rule(state, FLOAT_FUNCTION, FLOAT_USAGE)?;
    let decimal_places = read_decimal_places(state)?;
    let value = {
        let sim = borrow_state(state)?;
        key.and_then(|key| sim.game_rules.rules.get(&key))
            .map_or(0.0, |rule| rule.scaled_integer(decimal_places))
    };
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

/// VERIFIED on Retail and Forever (item 73, addendum): optional, truncated, and a value outside
/// 0 to 4294967295 raises on argument 2. The text is INFERRED.
fn read_decimal_places(state: &mut LuaState) -> LuaResult<u32> {
    let places = Option::<f64>::from_stack(state, 2)?.unwrap_or(0.0);
    if !(0.0..=f64::from(u32::MAX)).contains(&places) {
        let reason = format!(
            "outside of expected range 0 to {} - {FLOAT_USAGE}",
            u32::MAX
        );
        return Err(bad_argument(2, FLOAT_FUNCTION, &reason));
    }
    Ok(places as u32)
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
