//! Helpers shared across all widget method submodules.

use crate::lua_api::methods::table_get;
use crate::lua_bridge::stack_val;
use rilua::Val;
use rilua::vm::state::LuaState;
pub(super) use sim_base::lua_api::frame::methods::widgets::shared::bool_arg;
pub(super) use sim_base::lua_api::frame::methods::widgets::shared::opt_f32;
pub(super) use sim_base::lua_api::frame::methods::widgets::shared::opt_string;
pub(super) use sim_base::lua_api::frame::methods::widgets::shared::val_to_bool;
pub(super) use sim_base::lua_api::frame::methods::widgets::shared::val_to_f64;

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
