use super::runtime::{DrawnAnimation, drawn_animations};
use super::sampled_target_id;
use crate::lua_api::animation::{AnimGroupState, AnimState, AnimationType};
use crate::lua_api::frame::methods::widgets::texture::store_texture_vertex_color_bytes;
use crate::widget::{WidgetType, texture_alpha_byte};

pub(super) fn write_group_vertex_color_sample(sim: &mut crate::lua_api::SimState, group_id: u64) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    let updates: Vec<_> = drawn_animations(group)
        .into_iter()
        .filter_map(|drawn| resolve_vertex_color_update(sim, group, &drawn))
        .collect();
    for (target_id, [r, g, b, a]) in updates {
        store_texture_vertex_color_bytes(sim, target_id, [r, g, b], Some(a));
    }
}

fn resolve_vertex_color_update(
    sim: &crate::lua_api::SimState,
    group: &AnimGroupState,
    drawn: &DrawnAnimation,
) -> Option<(u64, [u8; 4])> {
    let animation = drawn.animation;
    if animation.anim_type != AnimationType::VertexColor {
        return None;
    }
    let target_id = sampled_target_id(sim, group.owner_frame_id, animation)?;
    let frame = sim.widgets.get(target_id)?;
    if frame.widget_type != WidgetType::Texture {
        return None;
    }
    Some((target_id, interpolate_rgba_bytes(animation, drawn.progress)))
}

fn interpolate_rgba_bytes(animation: &AnimState, progress: f64) -> [u8; 4] {
    let weight = (progress as f32 * 255.0) as i32;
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
