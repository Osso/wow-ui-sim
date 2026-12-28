//! `C_ChatInfo.GetColorForChatType` on every client but Wrath. Mists, Era and Anniversary: INFERRED
//! from the call in their stock `Blizzard_PrivateAurasUI.lua`. Contract: docs/specs/chat-type-colors.md.

use crate::c_api::ensure_namespace;
use crate::lua_api::globals::chat_window_verbs::chat_colors::color_of;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_ChatInfo")?;
    table_set_rust_fn_static(state, namespace, "GetColorForChatType", chat_type_color)
}

// The user's ChangeChatColor value, else the native default; nil for an unknown type.
fn chat_type_color(state: &mut LuaState) -> LuaResult<u32> {
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    let Val::Str(key) = value else {
        return Err(runtime_error("GetColorForChatType: expected chat type"));
    };
    let key = state
        .gc
        .string_arena
        .get(key)
        .ok_or_else(|| runtime_error("missing chat type"))?;
    let key = std::str::from_utf8(key.data())
        .map_err(|_| runtime_error("GetColorForChatType: invalid chat type"))?
        .to_uppercase();
    let color = color_of(&*borrow_state(state)?, &key);
    let Some((red, green, blue)) = color else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let create_color = crate::c_api::global_val(state, "CreateColor");
    let rgba = [
        Val::Num(red.into()),
        Val::Num(green.into()),
        Val::Num(blue.into()),
        Val::Num(1.0),
    ];
    let color = crate::lua_api::methods::call_function_state(state, create_color, &rgba)?;
    state.push(color);
    Ok(1)
}
