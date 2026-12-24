//! Path, Translation, Scale and Rotation change the drawing of a region, not
//! its layout.
//! SMOOTH is simulator policy: uniform Catmull–Rom, not established native parity.
use super::line_runtime::{
    origin_fraction, reset_group_line_presentation, scale_at, write_group_line_presentation,
};
use super::resolve_anim_target_id;
use super::vertex_color::{GroupTimeline, animation_progress};
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimState, AnimationType};
use crate::widget::{PivotChange, PivotTransform, RegionTransform};

/// Write what the group draws differently. A stopped or finished group draws
/// nothing differently; a paused one keeps what it drew last.
pub(super) fn apply_group_motion_state(sim: &mut SimState, group_id: u64) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    if group.paused {
        return;
    }
    if !group.playing && group.done {
        sim.widgets
            .set_group_region_transforms(group_id, Vec::new());
        reset_group_line_presentation(sim, group_id);
        return;
    }
    if !group.playing {
        return;
    }
    write_group_line_presentation(sim, group_id);
    let transforms = collect_region_transforms(sim, group_id);
    sim.widgets
        .set_group_region_transforms(group_id, transforms);
}

/// What one animation changes in the drawing of its target.
enum Change {
    Move([f32; 2]),
    Pivot(PivotTransform),
}

/// Per target, what the started animations of the group draw differently.
///
/// VERIFIED (clean-room 140): finished orders apply at progress 1 before the
/// current order, so their scale factors multiply.
fn collect_region_transforms(sim: &SimState, group_id: u64) -> Vec<(u64, RegionTransform)> {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return Vec::new();
    };
    let mut transforms: Vec<(u64, RegionTransform)> = Vec::new();
    let timeline = GroupTimeline::new(group);
    for animation in timeline.started_animations() {
        let Some(change) = sampled_change(animation, &timeline) else {
            continue;
        };
        let target = resolve_anim_target_id(sim, group.owner_frame_id, &animation.target);
        let Some(target) = target.filter(|id| sim.widgets.get(*id).is_some()) else {
            continue;
        };
        add_change(transform_of(&mut transforms, target), change);
    }
    transforms
}

/// Successive offsets add and successive pivot changes follow each other.
fn add_change(transform: &mut RegionTransform, change: Change) {
    match change {
        Change::Move([x, y]) => {
            transform.offset = [transform.offset[0] + x, transform.offset[1] + y];
        }
        Change::Pivot(pivot) => transform.pivots.push(pivot),
    }
}

fn transform_of(transforms: &mut Vec<(u64, RegionTransform)>, target: u64) -> &mut RegionTransform {
    let index = transforms.iter().position(|(id, _)| *id == target);
    let index = index.unwrap_or_else(|| {
        transforms.push((target, RegionTransform::default()));
        transforms.len() - 1
    });
    &mut transforms[index].1
}

fn sampled_change(animation: &AnimState, timeline: &GroupTimeline) -> Option<Change> {
    match animation.anim_type {
        AnimationType::Translation => {
            interpolate_translation(animation, timeline).map(Change::Move)
        }
        AnimationType::Scale => Some(Change::Pivot(sampled_scale(animation, timeline))),
        AnimationType::Rotation => sampled_rotation(animation, timeline).map(Change::Pivot),
        _ => interpolate_path(animation).map(Change::Move),
    }
}

/// A factor of 1 stays a change: a FontString takes only the current one.
fn sampled_scale(animation: &AnimState, timeline: &GroupTimeline) -> PivotTransform {
    let factors = scale_at(animation, sampled_progress(animation, timeline));
    pivot_transform(animation, PivotChange::Scale(factors))
}

fn sampled_rotation(animation: &AnimState, timeline: &GroupTimeline) -> Option<PivotTransform> {
    let degrees = animation.rotation_degrees * sampled_progress(animation, timeline);
    let angle = degrees.to_radians() as f32;
    (degrees % 360.0 != 0.0).then(|| pivot_transform(animation, PivotChange::Rotate(angle)))
}

fn sampled_progress(animation: &AnimState, timeline: &GroupTimeline) -> f64 {
    animation_progress(animation, timeline.elapsed_within_order(animation.order))
}

fn pivot_transform(animation: &AnimState, change: PivotChange) -> PivotTransform {
    PivotTransform {
        change,
        origin: origin_fraction(&animation.origin_point),
        origin_offset: animation.origin_offset.map(|v| v as f32),
    }
}

// VERIFIED (clean-room 136): `Translation` and Path offsets are UI units, y up.
fn interpolate_translation(animation: &AnimState, timeline: &GroupTimeline) -> Option<[f32; 2]> {
    if animation.duration <= 0.0 {
        return None;
    }
    let elapsed = timeline.elapsed_within_order(animation.order);
    let progress = animation_progress(animation, elapsed);
    Some(
        animation
            .translation_offset
            .map(|offset| (offset * progress) as f32),
    )
}

fn interpolate_path(animation: &AnimState) -> Option<[f32; 2]> {
    let is_supported_path = animation.anim_type == AnimationType::Path
        && matches!(animation.curve.as_str(), "NONE" | "SMOOTH")
        && animation.smoothing == "NONE";
    if !is_supported_path || animation.duration <= 0.0 {
        return None;
    }
    let points = animation.ordered_control_points();
    if points.len() < 2 {
        return None;
    }
    let segment_count = points.len() - 1;
    let progress = (animation.elapsed / animation.duration).clamp(0.0, 1.0);
    let segment_position = progress * segment_count as f64;
    let index = (segment_position.floor() as usize).min(segment_count - 1);
    let fraction = segment_position - index as f64;
    let offsets = [
        points[index.saturating_sub(1)].offset,
        points[index].offset,
        points[index + 1].offset,
        points[(index + 2).min(points.len() - 1)].offset,
    ];
    interpolate_segment(&animation.curve, offsets, fraction)
}

fn interpolate_segment(
    curve: &str,
    [previous, start, end, next]: [[f64; 2]; 4],
    fraction: f64,
) -> Option<[f32; 2]> {
    match curve {
        "NONE" => Some(std::array::from_fn(|axis| {
            (start[axis] + (end[axis] - start[axis]) * fraction) as f32
        })),
        "SMOOTH" => Some(std::array::from_fn(|axis| {
            catmull_rom(
                [previous[axis], start[axis], end[axis], next[axis]],
                fraction,
            ) as f32
        })),
        _ => None,
    }
}

fn catmull_rom([p0, p1, p2, p3]: [f64; 4], t: f64) -> f64 {
    0.5 * (2.0 * p1
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t * t * t)
}
