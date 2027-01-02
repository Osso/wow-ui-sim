//! Alpha gradient methods.

#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::frame::methods::methods_helpers::format_object_method;
use crate::lua_api::frame::methods::methods_helpers::numeric_f64;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, frame_id_from_stack,
    frame_id_from_stack_reject_fully_locked_down, table_get,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use crate::widget::{AlphaGradient, WidgetType};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::lua_api::globals::real::usage_errors::usage_error;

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
    // Answer 447: a cleared text has start -1 and length 0; INFERRED for a new one.
    let (start, length) = gradient.map_or((-1, 0), |gradient| (gradient.start, gradient.length));
    state.push(Val::Num(f64::from(start)));
    state.push(Val::Num(f64::from(length)));
    Ok(2)
}

/// A FontString reveals its text; a frame fades at its edges.
pub fn set_alpha_gradient(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let is_text = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.widget_type == WidgetType::FontString);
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

/// `FontString:SetAlphaGradient(start, length)` (answer 447). Returns whether the
/// fade still has letters to reach.
fn set_text_gradient(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let start = gradient_argument(state, 2)?;
    let length = gradient_argument(state, 3)?;
    let stored = stored_text_gradient(state, id, AlphaGradient { start, length })?;
    let mut sim = borrow_state_mut(state)?;
    let mut continuing = true;
    if let Some(frame) = sim.widgets.get_mut(id) {
        let unchanged = frame.alpha_gradient.as_deref() == stored.as_ref();
        let letters = crate::render::letter_count(frame.text.as_deref().unwrap_or(""));
        continuing = (unchanged && stored.is_some()) || (0..letters).contains(&start);
        frame.alpha_gradient = stored.map(Box::new);
    }
    drop(sim);
    state.push(Val::Bool(continuing));
    Ok(1)
}

/// A whole number, cut toward zero.
fn gradient_argument(state: &LuaState, index: i32) -> LuaResult<i32> {
    let value = numeric_f64(state, stack_val(state, index))
        .ok_or_else(|| usage_error(state, index, "Usage: self:SetAlphaGradient(start, length)"))?
        .trunc();
    if value < f64::from(i32::MIN) || value > f64::from(i32::MAX) || value.is_nan() {
        return Err(runtime_error(
            "SetAlphaGradient(): argument is outside the range of a 32-bit integer",
        ));
    }
    Ok(value as i32)
}

/// ASSUMPTION for 3.3.5: `FrameXML/QuestInfo.lua:107` calls `(0, 0)` on a text that
/// must stay visible, so a length of 0 removes the gradient there.
#[cfg(feature = "client-wrath")]
fn stored_text_gradient(
    _: &LuaState,
    _: u64,
    gradient: AlphaGradient,
) -> LuaResult<Option<AlphaGradient>> {
    Ok((gradient.length > 0).then_some(gradient))
}

/// The other clients refuse the call before they store a value (answer 447;
/// ASSUMPTION for Era and Anniversary).
#[cfg(not(feature = "client-wrath"))]
fn stored_text_gradient(
    state: &LuaState,
    id: u64,
    gradient: AlphaGradient,
) -> LuaResult<Option<AlphaGradient>> {
    if gradient.length > 0 {
        return Ok(Some(gradient));
    }
    let sim = borrow_state(state)?;
    let name = sim.widgets.get(id).and_then(|frame| frame.name.as_deref());
    let method = format_object_method(name, "FontString", "SetAlphaGradient");
    Err(runtime_error(format!(
        "{method}: length must be greater than 0"
    )))
}
