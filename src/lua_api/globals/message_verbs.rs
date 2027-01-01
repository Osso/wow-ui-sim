use crate::lua_api::globals::font_strings_collection::set_global_val;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_get;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_system::lua_api::globals::message_verbs::append_chat_frame_message;
use sim_system::lua_api::globals::message_verbs::append_message;
use sim_system::lua_api::globals::message_verbs::cancel_auction;
use sim_system::lua_api::globals::message_verbs::opt_string;
use sim_system::lua_api::globals::message_verbs::publish_whisper_inform;
use sim_system::lua_api::globals::message_verbs::random_roll;
use sim_system::lua_api::globals::message_verbs::send_addon_message;
use sim_system::lua_api::globals::message_verbs::whisper_echo_target;

/// `SendChatMessage(message, chatType, language, target)` — record the message.
/// AFK and DND change the local player's status and are not chat lines.
fn send_chat_message(state: &mut LuaState) -> LuaResult<u32> {
    let message = opt_string(state, 1);
    let chat_type = opt_string(state, 2);
    // arg 3 = language (string, ignored), arg 4 = target.
    let target = opt_string(state, 4);
    let status = super::chat_status::send_status(state, &chat_type, &message)?;
    let whisper_to = whisper_echo_target(&chat_type, &target);
    append_message(
        state,
        "chat",
        String::new(),
        message.clone(),
        chat_type,
        target,
    )?;
    match whisper_to {
        _ if status || message.is_empty() => {}
        Some(target) => publish_whisper_inform(state, &message, &target)?,
        None => append_chat_frame_message(state, message)?,
    }
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    if cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        LuaApiMut::register_function(lua, "RandomRoll", random_roll)?;
    }
    LuaApiMut::register_function(lua, "CancelAuction", cancel_auction)?;
    LuaApiMut::register_function(lua, "SendAddonMessage", send_addon_message)?;
    LuaApiMut::register_function(lua, "SendChatMessage", send_chat_message)?;
    #[cfg(not(feature = "client-wrath"))]
    super::chat_status::register_queries(lua)?;
    {
        let state = lua.state_mut();
        let chat_info = match table_get(state, Val::Table(state.global), "C_ChatInfo") {
            Val::Table(table_ref) => Val::Table(table_ref),
            _ => {
                let namespace = create_table(state);
                set_global_val(state, "C_ChatInfo", namespace);
                namespace
            }
        };
        if let Val::Table(chat_info_ref) = chat_info {
            table_set_rust_fn_static(state, chat_info_ref, "SendChatMessage", send_chat_message)?;
        }
    }
    Ok(())
}
