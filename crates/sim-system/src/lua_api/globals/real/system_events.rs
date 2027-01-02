//! W21: Retail 70688 and Forever 70707 event lookup and system messages.

use crate::lua_api::methods::{create_string, frame_ref, val_to_string};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetFramesRegisteredForEvent", registered_frames)?;
    LuaApiMut::register_function(lua, "SendSystemMessage", send_system_message)
}

fn text_argument(state: &mut LuaState, usage: &'static str) -> LuaResult<Val> {
    match stack_val(state, 1) {
        value @ Val::Str(_) => Ok(value),
        Val::Num(number) => Ok(create_string(state, &number.to_string())),
        _ => Err(plain_usage_error(state, usage)),
    }
}

fn registered_frames(state: &mut LuaState) -> LuaResult<u32> {
    let value = text_argument(state, r#"Usage: GetFramesRegisteredForEvent("event")"#)?;
    // Event keys are ASCII. Non-UTF-8 input cannot identify a specific event.
    let event = val_to_string(state, value).unwrap_or_default();
    let ids = crate::lua_api::script_helpers::registered_frame_ids(state, &event);
    let count = ids.len() as u32;
    for id in ids {
        let frame = frame_ref(state, id)?;
        state.push(frame);
    }
    Ok(count)
}

fn send_system_message(state: &mut LuaState) -> LuaResult<u32> {
    let message = text_argument(state, r#"Usage: SendSystemMessage("message")"#)?;
    // INFERRED: same synchronous local delivery as RandomRoll and channel owner replies.
    super::super::channel_verbs::publish_chat_list_message(
        state,
        "CHAT_MSG_SYSTEM",
        message,
        0,
        "",
    )?;
    Ok(0)
}
