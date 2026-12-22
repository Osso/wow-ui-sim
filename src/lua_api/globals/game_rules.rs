//! Admin inputs for game rules and display selection.

// Preserve existing Rust entry points; C_GameRules installs these same functions.
pub use crate::c_api::c_game_rules::{
    get_active_game_mode, get_game_mode_glue_screen_name, get_game_rule_as_float,
    get_game_rule_as_int, get_game_rule_as_string, is_game_rule_active, is_plunderstorm,
    register_all,
};
use crate::c_api::c_game_rules::{read_rule_key, read_rule_text};
use crate::c_api::game_mode_display;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_game_rules::{GameRuleKey, GameRuleValue, STANDARD};

/// Rule snapshot read before acquiring the mutable simulator borrow.
fn read_rule_value(state: &mut LuaState) -> Option<GameRuleValue> {
    match stack_val(state, 2) {
        Val::Num(number) => Some(GameRuleValue::from_number(number)),
        Val::Bool(true) => Some(GameRuleValue::true_marker()),
        Val::Str(value) => Some(GameRuleValue::from_text(
            read_rule_text(state, value).unwrap_or_default(),
        )),
        _ => None,
    }
}

/// Install an Enum-ID rule on Forever or a legacy name-keyed rule elsewhere.
/// `nil`, `false`, and unsupported value types remove the rule.
pub fn admin_set_game_rule(state: &mut LuaState) -> LuaResult<u32> {
    let Some(key) = read_rule_key(state) else {
        return Ok(0);
    };
    store_admin_game_rule(state, key)
}

/// Set an ID-keyed game-rule row for fixtures on profiles with name-keyed rules.
pub fn admin_set_game_rule_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let rule_id = i32::from_stack(state, 1)?;
    store_admin_game_rule(state, GameRuleKey::Id(rule_id))
}

fn store_admin_game_rule(state: &mut LuaState, key: GameRuleKey) -> LuaResult<u32> {
    let value = read_rule_value(state);
    borrow_state_mut(state)?.game_rules.set_rule(key, value);
    Ok(0)
}

pub fn admin_set_active_game_mode(state: &mut LuaState) -> LuaResult<u32> {
    let mode = Option::<f64>::from_stack(state, 1)?.map_or(STANDARD, |value| value as i32);
    let glue = Option::<String>::from_stack(state, 2)?.filter(|name| !name.is_empty());
    borrow_state_mut(state)?.game_rules.set_active_game_mode(
        mode,
        glue,
        game_mode_display::modern_profile(),
    );
    Ok(0)
}
