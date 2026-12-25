//! RGBA endpoint snapshots and texture application. The step of the group gives
//! the progress; the endpoint defaults are modeled inferences.
use super::fields::with_animation_state_mut;
use super::runtime::started_animations;
use super::sampled_target_id;
use crate::lua_api::animation::{AnimGroupState, AnimState, AnimationType};
use crate::lua_api::frame::methods::widgets::texture::store_texture_vertex_color_bytes;
use crate::lua_api::globals::font_strings_collection::colors::make_rilua_color_table;
use crate::lua_api::methods::{borrow_state, frame_id_from_stack, table_get};
use crate::lua_bridge::stack_val;
use crate::widget::{WidgetType, texture_alpha_byte};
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

pub(super) fn apply_group_vertex_color_state(sim: &mut crate::lua_api::SimState, group_id: u64) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    if group.playing && !group.paused {
        write_group_vertex_color_sample(sim, group_id);
    }
}

pub(super) fn write_group_vertex_color_sample(sim: &mut crate::lua_api::SimState, group_id: u64) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    let updates: Vec<_> = started_animations(group)
        .into_iter()
        .filter_map(|animation| resolve_vertex_color_update(sim, group, animation))
        .collect();
    for (target_id, [r, g, b, a]) in updates {
        store_texture_vertex_color_bytes(sim, target_id, [r, g, b], Some(a));
    }
}

fn resolve_vertex_color_update(
    sim: &crate::lua_api::SimState,
    group: &AnimGroupState,
    animation: &AnimState,
) -> Option<(u64, [u8; 4])> {
    if animation.anim_type != AnimationType::VertexColor {
        return None;
    }
    let target_id = sampled_target_id(sim, group.owner_frame_id, animation)?;
    let frame = sim.widgets.get(target_id)?;
    if frame.widget_type != WidgetType::Texture {
        return None;
    }
    Some((target_id, interpolate_rgba_bytes(animation)))
}

fn interpolate_rgba_bytes(animation: &AnimState) -> [u8; 4] {
    let weight = (animation.smooth_progress as f32 * 255.0) as i32;
    let end = color_bytes(animation.end_color);
    if weight == 255 {
        return end;
    }
    let start = color_bytes(animation.start_color);
    std::array::from_fn(|index| blend_channel(start[index], end[index], weight))
}

fn color_bytes(channels: [f64; 4]) -> [u8; 4] {
    std::array::from_fn(|index| texture_alpha_byte(channels[index] as f32))
}

fn blend_channel(start: u8, end: u8, weight: i32) -> u8 {
    let difference = (i32::from(end) - i32::from(start)) * weight;
    (i32::from(start) + (difference >> 8)) as u8
}
