//! VERIFIED: pr46-49-decomp-answers.md R88ap part A §3 (Retail 12.1.5).
//! UNKNOWN settings packet ingestion and refresh events remain unmodeled.
//! Forever parity is INFERRED "R88g9 (native evidence pending)". Only an integer rule 93 with
//! a nonzero low byte enables the button.
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_game_rules::GameRuleKey;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "CanShowSetRoleButton", can_show)
}

fn can_show(state: &mut LuaState) -> LuaResult<u32> {
    let style = borrow_state(state)?
        .game_rules
        .rules
        .get(&GameRuleKey::Id(93))
        .and_then(|rule| rule.integer_value);
    let enabled = style.is_some_and(|style| style & 0xff != 0);
    state.push(Val::Bool(enabled));
    Ok(1)
}
