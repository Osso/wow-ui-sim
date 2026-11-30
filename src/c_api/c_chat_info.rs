//! Explicit chat messaging restriction query and Retail producer guard.
// C_ChatInfo.IsLoggingChat: ChatInfoDocumentation.lua:363.

use crate::c_api::ensure_namespace;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

// Forever 70707 ChatInfoDocumentation.lua:292.
pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_ChatInfo")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "InChatMessagingLockdown",
        in_chat_messaging_lockdown,
    )?;
    register_window_queries(state, namespace)?;
    // Retail ChatInfoDocumentation.lua:406.
    #[cfg(feature = "client-retail")]
    table_set_rust_fn_static(
        state,
        namespace,
        "IsTimerunningPlayer",
        is_timerunning_player,
    )?;
    #[cfg(feature = "client-retail")]
    table_set_rust_fn_static(state, namespace, "IsLoggingChat", is_logging_chat)?;
    // Forever 70707 ChatInfoDocumentation.lua:485 declares the same expression arguments.
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    super::chat_expressions::register(state)?;
    Ok(())
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetChatMessagingLockdown", set_chat_messaging_lockdown)
}

#[cfg(feature = "client-wowforever")]
fn set_chat_messaging_lockdown(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(restricted) = crate::lua_bridge::stack_val(state, 1) else {
        return Err(runtime_error("SetChatMessagingLockdown: expected boolean"));
    };
    crate::lua_api::methods::borrow_state_mut(state)?.chat_messaging_lockdown = restricted;
    Ok(0)
}

/// Explicit rejection is simulator policy; native error wording is unknown.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) fn reject_chat_messaging_lockdown(
    state: &mut LuaState,
    operation: &str,
) -> LuaResult<()> {
    if borrow_state(state)?.chat_messaging_lockdown {
        return Err(runtime_error(format!(
            "{operation} is blocked during chat messaging lockdown"
        )));
    }
    Ok(())
}

fn in_chat_messaging_lockdown(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = borrow_state(state)?.chat_messaging_lockdown;
    state.push(Val::Bool(restricted));
    Ok(1)
}

// Both 70707 and 70783 ChatInfoDocumentation.lua:224,275 declare the queries.
fn register_window_queries(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    table_set_rust_fn_static(
        state,
        namespace,
        "GetNumReservedChatWindows",
        reserved_chat_windows,
    )?;
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(state, namespace, "GetColorForChatType", chat_type_color)?;
    }
    Ok(())
}

// INFERRED: the supplied count reserves the initial contiguous window indices.
fn reserved_chat_windows(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.chat_reserved_windows;
    state.push(Val::Num(f64::from(count)));
    Ok(1)
}

// INFERRED: ChangeChatColor supplies the per-type palette; absent observations return nil.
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
    let color = borrow_state(state)?.chat_type_colors.get(&key).copied();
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

#[cfg(feature = "client-retail")]
fn is_logging_chat(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.session_logging.chat;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(all(test, feature = "client-retail"))]
#[test]
fn chat_logging_query_tracks_session_toggle() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        LoggingChat(true)
        assert(C_ChatInfo.IsLoggingChat() == true)
        LoggingChat(false)
        assert(C_ChatInfo.IsLoggingChat() == false)
    "#,
        )
        .unwrap();
}

// INFERRED R88h123: chat decoration membership is supplied per GUID, independent
// of the local player's active season. Unknown GUIDs have no decoration.
#[cfg(feature = "client-retail")]
fn is_timerunning_player(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let guid = Option::<String>::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let is_member = guid.is_some_and(|guid| sim.chat_timerunning_players.contains(&guid));
    drop(sim);
    state.push(Val::Bool(is_member));
    Ok(1)
}

#[cfg(feature = "client-retail")]
pub(crate) fn register_timerunning_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetChatTimerunningPlayer", set_timerunning_player)
}

#[cfg(feature = "client-retail")]
fn set_timerunning_player(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let guid = String::from_stack(state, 1)?;
    let enabled = bool::from_stack(state, 2)?;
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if enabled {
        sim.chat_timerunning_players.insert(guid);
    } else {
        sim.chat_timerunning_players.remove(&guid);
    }
    Ok(0)
}
