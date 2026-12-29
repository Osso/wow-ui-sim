//! Alpha gradient methods.

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, frame_id_from_stack,
    frame_id_from_stack_reject_fully_locked_down, table_get,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub fn register(state: &mut LuaState, mt: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, mt, "ClearAlphaGradient", clear_alpha_gradient)?;
    table_set_rust_fn_static(state, mt, "HasAlphaGradient", has_alpha_gradient)?;
    table_set_rust_fn_static(state, mt, "SetAlphaGradient", set_alpha_gradient)?;
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(state, mt, "GetAlphaGradient", get_alpha_gradient)?;
    Ok(())
}

pub fn clear_alpha_gradient(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack_reject_fully_locked_down(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut(id) {
        frame.alpha_gradient = None;
    }
    sim.widgets.clear_edge_fade(id);
    Ok(0)
}

pub fn has_alpha_gradient(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let reveals_text = sim
        .widgets
        .get(id)
        .is_some_and(|frame| frame.alpha_gradient.is_some());
    let val = reveals_text || sim.widgets.has_edge_fade(id);
    drop(sim);
    state.push(Val::Bool(val));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn get_alpha_gradient(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let gradient = borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|frame| frame.alpha_gradient.as_deref().copied());
    let (start, length) = gradient
        .map(|gradient| (gradient.start, gradient.length))
        .unwrap_or((0.0, 0.0));
    state.push(Val::Num(start as f64));
    state.push(Val::Num(length as f64));
    Ok(2)
}

/// A FontString reveals its text; a frame fades at its edges.
pub fn set_alpha_gradient(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let is_text = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.widget_type == crate::widget::WidgetType::FontString);
    if is_text {
        set_text_gradient(state, id)
    } else {
        set_edge_gradient(state, id)
    }
}

fn set_edge_gradient(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let index = match stack_val(state, 2) {
        Val::Num(index) => index,
        _ => 0.0,
    };
    let vector = stack_val(state, 3);
    let vector = ["x", "y"].map(|axis| vector_component(state, vector, axis));
    borrow_state_mut(state)?
        .widgets
        .set_edge_fade(id, index, vector);
    Ok(0)
}

fn vector_component(state: &mut LuaState, vector: Val, axis: &str) -> f32 {
    let Val::Table(_) = vector else {
        return 0.0;
    };
    match table_get(state, vector, axis) {
        Val::Num(value) => value as f32,
        _ => 0.0,
    }
}

fn set_text_gradient(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let start = read_gradient_start(state);
    let length = read_gradient_length(state);
    let mut sim = borrow_state_mut(state)?;
    let mut continuing = true;
    if let Some(frame) = sim.widgets.get_mut(id) {
        let text = crate::render::strip_wow_markup(frame.text.as_deref().unwrap_or(""));
        continuing = start < text.chars().count() as f32;
        frame.alpha_gradient = Some(Box::new(crate::widget::AlphaGradient {
            start,
            length: length.max(0.0),
        }));
    }
    drop(sim);
    state.push(Val::Bool(continuing));
    Ok(1)
}

fn read_gradient_start(state: &mut LuaState) -> f32 {
    match stack_val(state, 2) {
        Val::Num(value) => value as f32,
        _ => 0.0,
    }
}

fn read_gradient_length(state: &mut LuaState) -> f32 {
    match stack_val(state, 3) {
        Val::Num(value) => value as f32,
        Val::Table(point) => match table_get(state, Val::Table(point), "y") {
            Val::Num(value) => value as f32,
            _ => 1.0,
        },
        _ => 1.0,
    }
}
