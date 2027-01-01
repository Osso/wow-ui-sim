use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::lua_api::globals::real::game_message_info::GameMessageInfo;

pub fn register_quest_choice_error(lua: &mut rilua::Lua) -> LuaResult<()> {
    rilua::LuaApiMut::register_function(lua, "QuestChooseRewardError", quest_choose_reward_error)
}

pub fn register_forever(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_quest_choice_error(lua)?;
    crate::lua_api::globals::security::register_native_function_with_flags(
        lua,
        "NotWhileDeadError",
        not_while_dead_error,
        3,
    )?;
    crate::lua_api::globals::security::register_native_function_with_flags(
        lua,
        "GetGameMessageInfo",
        query,
        3,
    )
}

// INFERRED: GameErrorDocumentation.lua:28; the panel manager rejects dead players.
pub fn not_while_dead_error(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_named_game_error(state, "LE_GAME_ERR_PLAYER_DEAD", "ERR_PLAYER_DEAD")?;
    Ok(0)
}

// INFERRED: QuestFrame.lua:150 and shipped quest-choice error identifiers.
fn quest_choose_reward_error(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_named_game_error(
        state,
        "LE_GAME_ERR_QUEST_MUST_CHOOSE",
        "ERR_QUEST_MUST_CHOOSE",
    )?;
    Ok(0)
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGameMessageInfo", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let Some(error_name) = Option::<String>::from_stack(state, 2)? else {
        borrow_state_mut(state)?.game_message_info.remove(&index);
        return Ok(0);
    };
    let info = GameMessageInfo {
        error_name,
        sound_kit: Option::<u32>::from_stack(state, 3)?,
        vocal_error: Option::<u32>::from_stack(state, 4)?,
    };
    borrow_state_mut(state)?
        .game_message_info
        .insert(index, info);
    Ok(0)
}

pub fn query(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let Some(info) = borrow_state(state)?.game_message_info.get(&index).cloned() else {
        return Ok(0);
    };
    let name = create_string(state, &info.error_name);
    state.push(name);
    state.push(optional_id(info.sound_kit));
    state.push(optional_id(info.vocal_error));
    Ok(3)
}

fn optional_id(id: Option<u32>) -> Val {
    id.map_or(Val::Nil, |id| Val::Num(f64::from(id)))
}
