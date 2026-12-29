//! Helpers shared across all widget method submodules.

use crate::lua_api::methods::{table_get, val_to_string};
use crate::lua_bridge::stack_val;
use rilua::Val;
use rilua::vm::state::LuaState;

pub(super) fn val_to_f64(val: Val) -> f64 {
    match val {
        Val::Num(n) => n,
        _ => 0.0,
    }
}

/// Native setters read a flag by its Lua truth: `0` and `""` are true (clean-room answers 356 and 450).
pub(super) fn val_to_bool(val: Val) -> bool {
    val.is_truthy()
}

pub(super) fn opt_string(state: &LuaState, index: i32) -> Option<String> {
    val_to_string(state, stack_val(state, index))
}

/// An argument that is absent or nil is false.
pub(super) fn bool_arg(state: &LuaState, index: i32) -> bool {
    val_to_bool(stack_val(state, index))
}

pub(super) fn opt_f32(state: &LuaState, index: i32) -> Option<f32> {
    crate::lua_api::frame::methods::methods_helpers::numeric_f32(state, stack_val(state, index))
}

pub(super) fn rgba_from_stack(state: &mut LuaState, start: i32) -> Option<crate::widget::Color> {
    rgba_with_alpha_presence_from_stack(state, start).map(|(color, _)| color)
}

pub(super) fn rgba_with_alpha_presence_from_stack(
    state: &mut LuaState,
    start: i32,
) -> Option<(crate::widget::Color, bool)> {
    let color = stack_val(state, start);
    let (r, g, b, alpha) = if matches!(color, Val::Table(_)) {
        (
            f32_from_table_field(state, color, "r")?,
            f32_from_table_field(state, color, "g")?,
            f32_from_table_field(state, color, "b")?,
            opt_f32(state, start + 1).or_else(|| f32_from_table_field(state, color, "a")),
        )
    } else {
        (
            opt_f32(state, start)?,
            opt_f32(state, start + 1)?,
            opt_f32(state, start + 2)?,
            opt_f32(state, start + 3),
        )
    };
    let rgba = crate::widget::Color::new(r, g, b, alpha.unwrap_or(1.0));
    Some((rgba, alpha.is_some()))
}

fn f32_from_table_field(state: &mut LuaState, table: Val, key: &str) -> Option<f32> {
    match table_get(state, table, key) {
        Val::Num(value) => Some(value as f32),
        _ => None,
    }
}

pub(super) fn animation_group_id_for_frame(
    sim: &crate::lua_api::SimState,
    frame_id: u64,
) -> Option<u64> {
    sim.anim_frame_to_group.get(&frame_id).copied().or_else(|| {
        sim.anim_frame_to_anim
            .get(&frame_id)
            .map(|(group_id, _)| *group_id)
    })
}
