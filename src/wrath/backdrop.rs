//! Wrath `Frame:SetBackdrop`. Later clients moved it to `BackdropTemplate`.
use crate::lua_api::methods::{borrow_state_mut, frame_id_from_stack, table_get, val_to_string};
use crate::lua_bridge::stack_val;
use crate::widget::Backdrop;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// `SetBackdrop(info)` replaces the frame's backdrop; `SetBackdrop(nil)` removes it.
pub(super) fn set_backdrop(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let backdrop = match stack_val(state, 2) {
        Val::Nil => Backdrop::default(),
        info @ Val::Table(_) => read_backdrop(state, info),
        _ => return Err(runtime_error("Usage: SetBackdrop(backdropTable or nil)")),
    };
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut_visual(id) {
        frame.backdrop = backdrop;
    }
    Ok(0)
}

fn read_backdrop(state: &mut LuaState, info: Val) -> Backdrop {
    let insets = table_get(state, info, "insets");
    let inset = match insets {
        Val::Table(_) => read_number(state, insets, "left"),
        _ => 0.0,
    };
    Backdrop {
        enabled: true,
        bg_file: read_text(state, info, "bgFile"),
        edge_file: read_text(state, info, "edgeFile"),
        edge_size: read_number(state, info, "edgeSize"),
        insets: inset,
        ..Backdrop::default()
    }
}

fn read_text(state: &mut LuaState, info: Val, key: &str) -> Option<String> {
    let value = table_get(state, info, key);
    val_to_string(state, value)
}

fn read_number(state: &mut LuaState, info: Val, key: &str) -> f32 {
    match table_get(state, info, key) {
        Val::Num(number) => number as f32,
        _ => 0.0,
    }
}
