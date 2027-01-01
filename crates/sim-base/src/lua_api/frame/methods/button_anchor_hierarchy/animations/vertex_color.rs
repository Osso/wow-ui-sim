//! RGBA endpoint snapshots and texture application. The step of the group gives
//! the progress; the endpoint defaults are modeled inferences.
use super::fields::with_animation_state_mut;
use crate::lua_api::animation::AnimState;
use crate::lua_api::globals::font_strings_collection::colors::make_rilua_color_table;
use crate::lua_api::methods::{borrow_state, frame_id_from_stack, table_get};
use crate::lua_bridge::stack_val;
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) const VERTEX_COLOR_METHODS: &[(&str, RustFn)] = &[
    ("SetStartColor", set_start_color),
    ("SetEndColor", set_end_color),
    ("GetStartColor", get_start_color),
    ("GetEndColor", get_end_color),
];

fn set_start_color(state: &mut LuaState) -> LuaResult<u32> {
    let color = read_rgba_argument(state)?;
    with_animation_state_mut(state, |animation| animation.start_color = color)?;
    Ok(0)
}

fn set_end_color(state: &mut LuaState) -> LuaResult<u32> {
    let color = read_rgba_argument(state)?;
    with_animation_state_mut(state, |animation| animation.end_color = color)?;
    Ok(0)
}

fn read_rgba_argument(state: &mut LuaState) -> LuaResult<[f64; 4]> {
    let input = stack_val(state, 2);
    if !matches!(input, Val::Table(_)) {
        return Err(rilua::runtime_error(
            "colorRGBA must be a table with numeric RGBA channels",
        ));
    }
    let mut color = [0.0; 4];
    for (index, channel) in ["r", "g", "b", "a"].iter().enumerate() {
        let Val::Num(value) = table_get(state, input, channel) else {
            return Err(rilua::runtime_error(format!(
                "colorRGBA.{channel} must be numeric"
            )));
        };
        color[index] = value;
    }
    Ok(color)
}

fn get_start_color(state: &mut LuaState) -> LuaResult<u32> {
    push_endpoint_color(state, |animation| animation.start_color)
}

fn get_end_color(state: &mut LuaState) -> LuaResult<u32> {
    push_endpoint_color(state, |animation| animation.end_color)
}

fn push_endpoint_color(
    state: &mut LuaState,
    select: impl FnOnce(&AnimState) -> [f64; 4],
) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    let channels = {
        let sim = borrow_state(state)?;
        let animation = sim
            .anim_frame_to_anim
            .get(&frame_id)
            .and_then(|(group_id, index)| {
                sim.animation_groups.get(group_id)?.animations.get(*index)
            })
            .ok_or_else(|| rilua::runtime_error("expected an animation"))?;
        select(animation)
    };
    let [r, g, b, a] = channels;
    let color = make_rilua_color_table(state, r, g, b, a)?;
    state.push(color);
    Ok(1)
}
