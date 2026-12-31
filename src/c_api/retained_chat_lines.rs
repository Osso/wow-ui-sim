//! Host observations of original chat lines retained by the client.
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

#[derive(Default)]
pub(crate) struct RetainedChatLine {
    text: Option<String>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) sender: Option<ChatLineSender>,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) struct ChatLineSender {
    pub(crate) guid: String,
    pub(crate) name: String,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "IsValidChatLine", is_valid_chat_line)?;
    table_set_rust_fn_static(state, namespace, "GetChatLineText", get_chat_line_text)?;
    // Retail and Forever ChatInfoDocumentation.lua:146–175.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, namespace, "GetChatLineSenderGUID", sender_guid)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, namespace, "GetChatLineSenderName", sender_name)?;
    Ok(())
}

fn is_valid_chat_line(state: &mut LuaState) -> LuaResult<u32> {
    let id = match stack_val(state, 1) {
        Val::Num(id) if id.is_finite() && id.fract() == 0.0 && id > 0.0 => Some(id as i64),
        _ => None,
    };
    let valid = {
        let sim = borrow_state(state)?;
        id.is_some_and(|id| sim.retained_chat_lines.contains_key(&id))
    };
    state.push(Val::Bool(valid));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    let builder = builder
        .set_function("SetChatLineRetained", set_retained)?
        .set_function("SetRetainedChatLineText", set_text)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = builder.set_function("SetRetainedChatLineSender", set_sender)?;
    Ok(builder)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_retained(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::borrow_state_mut;
    use crate::lua_bridge::FromStack;
    let id = i64::from_stack(state, 1)?;
    let retained = bool::from_stack(state, 2)?;
    if id <= 0 {
        return Err(rilua::runtime_error("expected positive chat line ID"));
    }
    let mut sim = borrow_state_mut(state)?;
    if retained {
        sim.retained_chat_lines.entry(id).or_default();
    } else {
        sim.retained_chat_lines.remove(&id);
    }
    Ok(0)
}

// Retail and Forever ChatInfoDocumentation.lua:178–191.
fn get_chat_line_text(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::create_string;
    use crate::lua_bridge::FromStack;
    let id = i64::from_stack(state, 1)?;
    let text = borrow_state(state)?
        .retained_chat_lines
        .get(&id)
        .and_then(|line| line.text.clone());
    let value = text
        .map(|text| create_string(state, &text))
        .unwrap_or(Val::Nil);
    state.push(value);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_text(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::borrow_state_mut;
    use crate::lua_bridge::FromStack;
    let id = i64::from_stack(state, 1)?;
    let text = String::from_stack(state, 2)?;
    if id <= 0 {
        return Err(rilua::runtime_error("expected positive chat line ID"));
    }
    let mut sim = borrow_state_mut(state)?;
    sim.retained_chat_lines.entry(id).or_default().text = Some(text);
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn sender_guid(state: &mut LuaState) -> LuaResult<u32> {
    publish_sender_field(state, |sender| &sender.guid)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn sender_name(state: &mut LuaState) -> LuaResult<u32> {
    publish_sender_field(state, |sender| &sender.name)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn publish_sender_field(
    state: &mut LuaState,
    select: impl FnOnce(&ChatLineSender) -> &str,
) -> LuaResult<u32> {
    use crate::lua_api::methods::create_string;
    use crate::lua_bridge::FromStack;
    use rilua::table_security::wrap_host_secret_string;
    let id = i64::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let restricted = sim.chat_messaging_lockdown();
    let text = sim
        .retained_chat_lines
        .get(&id)
        .and_then(|line| line.sender.as_ref())
        .map(|sender| select(sender).to_owned());
    drop(sim);
    let value = match text {
        Some(text) if restricted => wrap_host_secret_string(state, &text),
        Some(text) => create_string(state, &text),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_sender(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::borrow_state_mut;
    use crate::lua_bridge::FromStack;
    let id = i64::from_stack(state, 1)?;
    let guid = String::from_stack(state, 2)?;
    let name = String::from_stack(state, 3)?;
    if id <= 0 || guid.is_empty() || name.is_empty() {
        return Err(rilua::runtime_error(
            "SetRetainedChatLineSender: expected a positive line ID and a sender",
        ));
    }
    let mut sim = borrow_state_mut(state)?;
    sim.retained_chat_lines.entry(id).or_default().sender = Some(ChatLineSender { guid, name });
    Ok(0)
}
