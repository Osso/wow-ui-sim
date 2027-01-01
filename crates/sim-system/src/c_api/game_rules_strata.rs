//! Frame strata projection of supplied game-rule values.
use crate::lua_api::methods::{borrow_state, create_string};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_game_rules::GameRuleValue;

const USAGE: &str = "Usage: local frameStrata = C_GameRules.GetGameRuleAsFrameStrata(gameRule)";
const STRATA: [&str; 10] = [
    "WORLD",
    "BACKGROUND",
    "LOW",
    "MEDIUM",
    "HIGH",
    "DIALOG",
    "FULLSCREEN",
    "FULLSCREEN_DIALOG",
    "TOOLTIP",
    "BLIZZARD",
];

pub(crate) fn query(state: &mut LuaState) -> LuaResult<u32> {
    let key = super::c_game_rules::read_rule_id(state, "GetGameRuleAsFrameStrata", USAGE)?;
    let payload = borrow_state(state)?
        .game_rules
        .rules
        .get(&key)
        .map(GameRuleValue::raw_payload);
    let result = payload.map(|value| {
        usize::try_from(value)
            .ok()
            .and_then(|index| STRATA.get(index))
            .copied()
            .unwrap_or("UNKNOWN")
    });
    let result = match result {
        Some(text) => create_string(state, text),
        None => Val::Nil,
    };
    state.push(result);
    Ok(1)
}
