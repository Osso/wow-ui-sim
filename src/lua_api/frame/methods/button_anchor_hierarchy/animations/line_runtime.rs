//! `LineScale`, `LineTranslation` and `Scale` change how a Line region is drawn.
//! `Translation` uses the region offsets of `path_runtime`.
//! Labels of the rules are in `docs/specs/line-geometry.md`.
use super::resolve_anim_target_id;
use super::vertex_color::{GroupTimeline, animation_progress};
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimGroupState, AnimState, AnimationType};
use crate::widget::{Frame, LinePresentation, WidgetType};

/// Draw the group's Line targets at its current time.
pub(super) fn write_group_line_presentation(sim: &mut SimState, group_id: u64) {
    present_group_lines(sim, group_id, true);
}

/// Draw the group's Line targets as set again.
pub(super) fn reset_group_line_presentation(sim: &mut SimState, group_id: u64) {
    present_group_lines(sim, group_id, false);
}

/// Clear what the group animates on each Line, then apply the started
/// animations, earlier orders first.
fn present_group_lines(sim: &mut SimState, group_id: u64, apply: bool) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    let mut updates = cleared_presentations(sim, group);
    if updates.is_empty() {
        return;
    }
    if apply {
        compose_started(sim, group, &mut updates);
    }
    for (id, presentation) in updates {
        write_presentation(sim, id, presentation);
    }
}

/// Each Line the group animates, without what the group animates on it.
fn cleared_presentations(sim: &SimState, group: &AnimGroupState) -> Vec<(u64, LinePresentation)> {
    let mut updates: Vec<(u64, LinePresentation)> = Vec::new();
    for animation in group.animations.iter().filter(|a| is_line_animation(a)) {
        let Some(line) = target_line(sim, group, animation) else {
            continue;
        };
        let index = updates.iter().position(|(id, _)| *id == line.id);
        let index = index.unwrap_or_else(|| {
            updates.push((line.id, line.line_presentation));
            updates.len() - 1
        });
        clear_animated(animation.anim_type, &mut updates[index].1);
    }
    updates
}

fn compose_started(
    sim: &SimState,
    group: &AnimGroupState,
    updates: &mut [(u64, LinePresentation)],
) {
    let timeline = GroupTimeline::new(group);
    for animation in timeline.started_animations() {
        let line_id = target_line(sim, group, animation).map(|line| line.id);
        let update = updates.iter_mut().find(|(id, _)| Some(*id) == line_id);
        if let Some((_, presentation)) = update.filter(|_| is_line_animation(animation)) {
            compose_animation(&timeline, animation, presentation);
        }
    }
}

fn target_line<'a>(
    sim: &'a SimState,
    group: &AnimGroupState,
    animation: &AnimState,
) -> Option<&'a Frame> {
    let target = resolve_anim_target_id(sim, group.owner_frame_id, &animation.target)?;
    let line = sim.widgets.get(target)?;
    (line.widget_type == WidgetType::Line).then_some(line)
}

fn clear_animated(anim_type: AnimationType, line: &mut LinePresentation) {
    let neutral = LinePresentation::default();
    match anim_type {
        AnimationType::LineScale => {
            line.scale = neutral.scale;
            (line.pivot, line.pivot_offset) = (neutral.pivot, neutral.pivot_offset);
        }
        AnimationType::Scale => {
            line.screen_scale = neutral.screen_scale;
            line.screen_origin = neutral.screen_origin;
            line.screen_origin_offset = neutral.screen_origin_offset;
        }
        _ => line.offset = neutral.offset,
    }
}

/// Successive scales multiply and successive offsets add.
fn compose_animation(timeline: &GroupTimeline, animation: &AnimState, line: &mut LinePresentation) {
    let elapsed = timeline.elapsed_within_order(animation.order);
    let progress = animation_progress(animation, elapsed);
    let origin_offset = animation.origin_offset.map(|v| v as f32);
    match animation.anim_type {
        AnimationType::LineScale => {
            line.scale = multiplied(line.scale, scale_at(animation, progress));
            line.pivot = pivot_fraction(&animation.origin_point);
            line.pivot_offset = origin_offset;
        }
        AnimationType::Scale => {
            line.screen_scale = multiplied(line.screen_scale, scale_at(animation, progress));
            line.screen_origin = screen_fraction(&animation.origin_point);
            line.screen_origin_offset = origin_offset;
        }
        _ => {
            let offset = animation.translation_offset.map(|v| (v * progress) as f32);
            line.offset = [line.offset[0] + offset[0], line.offset[1] + offset[1]];
        }
    }
}

fn multiplied(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] * b[0], a[1] * b[1]]
}

/// Origin point as fractions of a rect from its left and top.
fn screen_fraction(origin_point: &str) -> [f32; 2] {
    let [along, across] = pivot_fraction(origin_point);
    [along, 0.5 - across]
}

fn is_line_animation(animation: &AnimState) -> bool {
    matches!(
        animation.anim_type,
        AnimationType::LineScale | AnimationType::LineTranslation | AnimationType::Scale
    )
}

fn scale_at(animation: &AnimState, progress: f64) -> [f32; 2] {
    std::array::from_fn(|axis| {
        let from = animation.scale_from[axis];
        (from + (animation.scale_to[axis] - from) * progress) as f32
    })
}

/// VERIFIED (clean-room 132): `LEFT` is the start point and `RIGHT` the end,
/// for every direction of the line; `CENTER` is the midpoint. `TOP` and `BOTTOM`
/// origins keep an edge of the stroke. INFERRED: the top edge is on the left of
/// the direction from start to end.
fn pivot_fraction(origin_point: &str) -> [f32; 2] {
    let along = if origin_point.ends_with("LEFT") {
        0.0
    } else if origin_point.ends_with("RIGHT") {
        1.0
    } else {
        0.5
    };
    let across = if origin_point.starts_with("TOP") {
        0.5
    } else if origin_point.starts_with("BOTTOM") {
        -0.5
    } else {
        0.0
    };
    [along, across]
}

fn write_presentation(sim: &mut SimState, id: u64, presentation: LinePresentation) {
    let changed = sim
        .widgets
        .get(id)
        .is_some_and(|line| line.line_presentation != presentation);
    if changed && let Some(line) = sim.widgets.get_mut_visual(id) {
        line.line_presentation = presentation;
    }
}
