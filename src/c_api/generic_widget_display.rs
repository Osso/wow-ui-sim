//! Host-driven generic widget display and its original dialog responses.
use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state_mut, create_string, create_table, table_set};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Default, Debug)]
pub struct GenericWidgetDisplay {
    pub active: Option<u32>,
    pub last_acknowledged: Option<u32>,
    pub last_closed: Option<u32>,
}

fn supported() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

// UIGenericWidgetDisplayDocumentation.lua:11,15 (both profiles).
pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !supported() {
        return Ok(());
    }
    let ns = ensure_namespace(state, "C_GenericWidgetDisplay")?;
    table_set_rust_fn_static(state, ns, "Acknowledge", acknowledge)?;
    table_set_rust_fn_static(state, ns, "Close", close)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !supported() {
        return Ok(builder);
    }
    builder.set_function("ShowGenericWidgetDisplay", show_display)
}

fn show_display(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let title = String::from_stack(state, 2)?;
    let extra = String::from_stack(state, 3)?;
    let width = f64::from_stack(state, 4)?;
    let height = f64::from_stack(state, 5)?;
    borrow_state_mut(state)?.generic_widget_display.active = Some(id);
    let info = create_table(state);
    state.push(info);
    for (key, text) in [("title", title), ("extraButtonText", extra)] {
        let text = create_string(state, &text);
        table_set(state, info, key, text);
    }
    table_set(state, info, "frameWidth", Val::Num(width));
    table_set(state, info, "frameHeight", Val::Num(height));
    fire_named_event_state(state, "GENERIC_WIDGET_DISPLAY_SHOW", &[info]);
    state.pop();
    Ok(0)
}

fn acknowledge(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let display = &mut sim.generic_widget_display;
    if let Some(id) = display.active {
        display.last_acknowledged = Some(id);
    }
    Ok(0)
}

fn close(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let display = &mut sim.generic_widget_display;
    if let Some(id) = display.active.take() {
        display.last_closed = Some(id);
    }
    Ok(0)
}
