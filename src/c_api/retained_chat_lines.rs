//! Host observations of original chat lines retained by the client.
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "IsValidChatLine", is_valid_chat_line)?;
    table_set_rust_fn_static(state, namespace, "GetChatLineText", get_chat_line_text)
}

fn is_valid_chat_line(state: &mut LuaState) -> LuaResult<u32> {
    let id = match stack_val(state, 1) {
        Val::Num(id) if id.is_finite() && id.fract() == 0.0 && id > 0.0 => Some(id as i64),
        _ => None,
    };
    let valid = {
        let sim = borrow_state(state)?;
        id.is_some_and(|id| sim.retained_chat_lines.contains(&id))
    };
    state.push(Val::Bool(valid));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder
        .set_function("SetChatLineRetained", set_retained)?
        .set_function("SetRetainedChatLineText", set_text)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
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
        sim.retained_chat_lines.insert(id);
    } else {
        sim.retained_chat_lines.remove(&id);
        sim.retained_chat_text.remove(&id);
    }
    Ok(0)
}

// Retail and Forever ChatInfoDocumentation.lua:178–191.
fn get_chat_line_text(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::create_string;
    use crate::lua_bridge::FromStack;
    let id = i64::from_stack(state, 1)?;
    let text = borrow_state(state)?.retained_chat_text.get(&id).cloned();
    let value = text
        .map(|text| create_string(state, &text))
        .unwrap_or(Val::Nil);
    state.push(value);
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_text(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::borrow_state_mut;
    use crate::lua_bridge::FromStack;
    let id = i64::from_stack(state, 1)?;
    let text = String::from_stack(state, 2)?;
    if id <= 0 {
        return Err(rilua::runtime_error("expected positive chat line ID"));
    }
    let mut sim = borrow_state_mut(state)?;
    sim.retained_chat_lines.insert(id);
    sim.retained_chat_text.insert(id, text);
    Ok(0)
}
