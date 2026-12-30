use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack};
use crate::lua_bridge::{IntoStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

fn checkbutton_set_checked(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    // Original Wrath FrameXML/ActionButton.lua:302-310 uses SetChecked(1/0).
    // Numeric flags are a bounded simulator contract, not generic Lua truthiness.
    let checked = match stack_val(state, 2) {
        Val::Bool(value) => value,
        Val::Num(value) => value != 0.0,
        Val::Str(text) => wrath_string_flag(state, text),
        _ => false,
    };
    borrow_state_mut(state)?.set_button_checked(id, checked);
    Ok(0)
}

/// Wrath passes "1"/"0" (InterfaceOptionsPanels.xml:589) and "true"/"false"
/// (SpellBookFrame.lua:405-412).
fn wrath_string_flag(state: &LuaState, text: GcRef<rilua::vm::string::LuaString>) -> bool {
    crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath
        && state
            .gc
            .string_arena
            .get(text)
            .is_some_and(|text| matches!(text.data(), b"1" | b"true"))
}

pub(in crate::lua_api::frame::methods) fn toggle_checkbutton_for_click(
    state: &mut LuaState,
    id: u64,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if !is_checkbutton(&sim, id) {
        return Ok(());
    }

    let checked = !sim.is_button_checked(id);
    sim.set_button_checked(id, checked);
    Ok(())
}

fn is_checkbutton(sim: &crate::lua_api::SimState, id: u64) -> bool {
    sim.widgets
        .get(id)
        .map(|frame| frame.widget_type == crate::widget::WidgetType::CheckButton)
        .unwrap_or(false)
}

fn checkbutton_get_checked(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let checked = borrow_state(state)?.is_button_checked(id);
    checked.into_stack(state)
}

pub(in crate::lua_api::frame::methods::widgets) fn register_checkbutton(
    state: &mut LuaState,
    metatable: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, metatable, "SetChecked", checkbutton_set_checked)?;
    table_set_rust_fn_static(state, metatable, "GetChecked", checkbutton_get_checked)?;
    Ok(())
}
