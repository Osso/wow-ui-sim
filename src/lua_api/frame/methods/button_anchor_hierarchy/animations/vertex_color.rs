//! RGBA endpoint snapshots and texture application. Lifecycle and smoothing
//! policies are modeled inferences; native parity beyond the literal example is unknown.
use super::fields::with_animation_state_mut;
use super::resolve_anim_target_id;
use crate::lua_api::animation::{AnimGroupState, AnimState, AnimationType};
use crate::lua_api::frame::methods::widgets::texture::store_texture_vertex_color_bytes;
use crate::lua_api::globals::font_strings_collection::colors::make_rilua_color_table;
use crate::lua_api::methods::{borrow_state, frame_id_from_stack, table_get};
use crate::lua_bridge::stack_val;
use crate::widget::{WidgetType, texture_alpha_byte};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

pub(in crate::lua_api::frame::methods::button_anchor_hierarchy) fn animation_set_start_color(
    state: &mut LuaState,
) -> LuaResult<u32> {
    let color = read_rgba_argument(state)?;
    with_animation_state_mut(state, |animation| animation.start_color = color)?;
    Ok(0)
}

pub(in crate::lua_api::frame::methods::button_anchor_hierarchy) fn animation_set_end_color(
    state: &mut LuaState,
) -> LuaResult<u32> {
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

pub(in crate::lua_api::frame::methods::button_anchor_hierarchy) fn animation_get_start_color(
    state: &mut LuaState,
) -> LuaResult<u32> {
    push_endpoint_color(state, |animation| animation.start_color)
}

pub(in crate::lua_api::frame::methods::button_anchor_hierarchy) fn animation_get_end_color(
    state: &mut LuaState,
) -> LuaResult<u32> {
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
    let timeline = GroupTimeline::new(group);
    let updates: Vec<_> = timeline
        .started_animations()
        .into_iter()
        .filter_map(|animation| resolve_vertex_color_update(sim, &timeline, animation))
        .collect();
    for (target_id, [r, g, b, a]) in updates {
        store_texture_vertex_color_bytes(sim, target_id, [r, g, b], Some(a));
    }
}

fn resolve_vertex_color_update(
    sim: &crate::lua_api::SimState,
    timeline: &GroupTimeline,
    animation: &AnimState,
) -> Option<(u64, [u8; 4])> {
    if animation.anim_type != AnimationType::VertexColor {
        return None;
    }
    let group = timeline.group;
    let target_id = resolve_anim_target_id(sim, group.owner_frame_id, &animation.target)?;
    let frame = sim.widgets.get(target_id)?;
    if frame.widget_type != WidgetType::Texture {
        return None;
    }
    let forward_completion = group.done && !group.playing && !group.reverse;
    let bytes = if forward_completion {
        color_bytes(animation.end_color)
    } else {
        let within_order = timeline.elapsed_within_order(animation.order);
        interpolate_rgba_bytes(animation, within_order)
    };
    Some((target_id, bytes))
}

/// The times of a group's orders. They are built once for a pass over the group,
/// not once for each of its animations.
pub(super) struct GroupTimeline<'a> {
    pub(super) group: &'a AnimGroupState,
    /// Group times at which the animations of each order begin and end.
    order_spans: BTreeMap<u32, (f64, f64)>,
}

impl<'a> GroupTimeline<'a> {
    pub(super) fn new(group: &'a AnimGroupState) -> Self {
        let mut order_spans = BTreeMap::<u32, (f64, f64)>::new();
        for animation in &group.animations {
            let (_, longest) = order_spans.entry(animation.order).or_default();
            *longest = longest.max(animation.total_time());
        }
        // Replace the longest duration of each order with its start and end.
        let mut now = 0.0;
        for span in order_spans.values_mut() {
            let end = now + span.1;
            *span = (now, end);
            now = end;
        }
        Self { group, order_spans }
    }

    /// `order` is the order of an animation of the group.
    pub(super) fn elapsed_within_order(&self, order: u32) -> f64 {
        (self.group.elapsed - self.order_spans[&order].0).max(0.0)
    }

    /// Whether playback has reached the order of the animation.
    fn has_started(&self, animation: &AnimState) -> bool {
        let (start, end) = self.order_spans[&animation.order];
        match self.group.reverse {
            true => self.group.elapsed <= end,
            false => self.group.elapsed >= start,
        }
    }

    /// Animations that apply to their targets, in the order of playback.
    ///
    /// VERIFIED (clean-room 132): in forward play a later order applies nothing
    /// while an earlier one plays, and finished orders keep their final values.
    /// VERIFIED (clean-room 136): reverse play starts at the highest order; the
    /// higher orders apply at progress 0, and a lower order applies nothing.
    pub(super) fn started_animations(&self) -> Vec<&'a AnimState> {
        let mut started: Vec<&AnimState> = self
            .group
            .animations
            .iter()
            .filter(|animation| self.has_started(animation))
            .collect();
        // The order that plays comes last: its changes are the current ones.
        match self.group.reverse {
            true => started.sort_by_key(|animation| std::cmp::Reverse(animation.order)),
            false => started.sort_by_key(|animation| animation.order),
        }
        started
    }
}

fn interpolate_rgba_bytes(animation: &AnimState, elapsed: f64) -> [u8; 4] {
    let progress = animation_progress(animation, elapsed) as f32;
    let weight = (progress * 255.0) as i32;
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

pub(super) fn animation_progress(animation: &AnimState, elapsed: f64) -> f64 {
    let progress = if elapsed <= animation.start_delay {
        0.0
    } else if animation.duration <= 0.0 {
        1.0
    } else {
        ((elapsed - animation.start_delay) / animation.duration).clamp(0.0, 1.0)
    };
    smooth_progress(progress, &animation.smoothing)
}

fn smooth_progress(progress: f64, smoothing: &str) -> f64 {
    match smoothing {
        "IN" => progress * progress,
        "OUT" => 1.0 - (1.0 - progress).powi(2),
        "IN_OUT" if progress < 0.5 => 2.0 * progress * progress,
        "IN_OUT" => 1.0 - 2.0 * (1.0 - progress).powi(2),
        _ => progress,
    }
}
