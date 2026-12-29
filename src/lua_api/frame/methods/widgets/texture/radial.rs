//! Radial progress methods of a texture (12.1), and storage for the SVG methods.
//! See `docs/specs/radial-progress.md`.

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, frame_id_from_stack, get_or_create_frame_fields, table_get,
    table_set,
};
use crate::widget::RadialProgress;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

fn fields(state: &mut LuaState) -> LuaResult<Val> {
    let id = frame_id_from_stack(state, 1)?;
    Ok(get_or_create_frame_fields(state, id))
}

fn stack_number(state: &mut LuaState, index: i32) -> f64 {
    match crate::lua_bridge::stack_val(state, index) {
        Val::Num(value) => value,
        _ => 0.0,
    }
}

fn change(state: &mut LuaState, change: impl FnOnce(&mut RadialProgress)) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    borrow_state_mut(state)?
        .widgets
        .change_radial_progress(id, change);
    Ok(0)
}

fn read(state: &mut LuaState) -> LuaResult<RadialProgress> {
    let id = frame_id_from_stack(state, 1)?;
    let progress = borrow_state(state)?.widgets.radial_progress(id);
    Ok(progress.unwrap_or_default())
}

pub(super) fn clear_radial_progress_bar(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    borrow_state_mut(state)?.widgets.clear_radial_progress(id);
    Ok(0)
}

pub(super) fn set_radial_progress_bar_percent(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_number(state, 2);
    change(state, |progress| progress.percent = value)
}

pub(super) fn get_radial_progress_bar_percent(state: &mut LuaState) -> LuaResult<u32> {
    let value = read(state)?.percent;
    state.push(Val::Num(value));
    Ok(1)
}

pub(super) fn set_radial_progress_bar_start_offset(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_number(state, 2);
    change(state, |progress| progress.start_offset = value)
}

pub(super) fn get_radial_progress_bar_start_offset(state: &mut LuaState) -> LuaResult<u32> {
    let value = read(state)?.start_offset;
    state.push(Val::Num(value));
    Ok(1)
}

pub(super) fn set_radial_progress_bar_end_offset(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_number(state, 2);
    change(state, |progress| progress.end_offset = value)
}

pub(super) fn get_radial_progress_bar_end_offset(state: &mut LuaState) -> LuaResult<u32> {
    let value = read(state)?.end_offset;
    state.push(Val::Num(value));
    Ok(1)
}

pub(super) fn set_radial_progress_bar_feather(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_number(state, 2);
    change(state, |progress| progress.feather = value)
}

pub(super) fn get_radial_progress_bar_feather(state: &mut LuaState) -> LuaResult<u32> {
    let value = read(state)?.feather;
    state.push(Val::Num(value));
    Ok(1)
}

pub(super) fn set_radial_progress_bar_reverse(state: &mut LuaState) -> LuaResult<u32> {
    let reverse = matches!(crate::lua_bridge::stack_val(state, 2), Val::Bool(true));
    change(state, |progress| progress.reverse = reverse)
}

pub(super) fn get_radial_progress_bar_reverse(state: &mut LuaState) -> LuaResult<u32> {
    let reverse = read(state)?.reverse;
    state.push(Val::Bool(reverse));
    Ok(1)
}

pub(super) fn set_visual_radial_progress_bar_mode(state: &mut LuaState) -> LuaResult<u32> {
    change(state, |_| ())
}

pub(super) fn clear_svg(state: &mut LuaState) -> LuaResult<u32> {
    let fields = fields(state)?;
    table_set(state, fields, "__svgFileID", Val::Nil);
    Ok(0)
}

pub(super) fn set_svg(state: &mut LuaState) -> LuaResult<u32> {
    let fields = fields(state)?;
    let file_id = match crate::lua_bridge::stack_val(state, 2) {
        Val::Num(value) => Val::Num(value),
        Val::Str(value) => Val::Str(value),
        _ => Val::Nil,
    };
    table_set(state, fields, "__svgFileID", file_id);
    Ok(0)
}

pub(super) fn get_svg_file_id(state: &mut LuaState) -> LuaResult<u32> {
    let fields = fields(state)?;
    let file_id = table_get(state, fields, "__svgFileID");
    state.push(file_id);
    Ok(1)
}

pub(super) fn has_svg(state: &mut LuaState) -> LuaResult<u32> {
    let fields = fields(state)?;
    let file_id = table_get(state, fields, "__svgFileID");
    state.push(Val::Bool(!matches!(file_id, Val::Nil)));
    Ok(1)
}
