//! Path and Translation move the drawing of a region, not its layout.
//! SMOOTH is simulator policy: uniform Catmull–Rom, not established native parity.
use super::line_runtime::{reset_group_line_presentation, write_group_line_presentation};
use super::resolve_anim_target_id;
use super::vertex_color::{animation_progress, elapsed_within_order, has_started};
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimGroupState, AnimState, AnimationType, LoopType};
use crate::widget::RegionTransform;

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
    if !group.playing || group.looping != LoopType::None {
        return;
    }
    write_group_line_presentation(sim, group_id);
    let transforms = collect_region_transforms(sim, group_id);
    sim.widgets
        .set_group_region_transforms(group_id, transforms);
}

/// Per target, the summed displacement of the started Translation and Path
/// animations of the group.
fn collect_region_transforms(sim: &SimState, group_id: u64) -> Vec<(u64, RegionTransform)> {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return Vec::new();
    };
    let mut transforms: Vec<(u64, RegionTransform)> = Vec::new();
    let started = group.animations.iter().filter(|a| has_started(group, a));
    for animation in started {
        let Some(displacement) = motion_displacement(animation, group) else {
            continue;
        };
        let target = resolve_anim_target_id(sim, group.owner_frame_id, &animation.target);
        let Some(target) = target.filter(|id| sim.widgets.get(*id).is_some()) else {
            continue;
        };
        let sum = &mut transform_of(&mut transforms, target).offset;
        *sum = [sum[0] + displacement[0], sum[1] + displacement[1]];
    }
    transforms
}

fn transform_of(transforms: &mut Vec<(u64, RegionTransform)>, target: u64) -> &mut RegionTransform {
    let index = transforms.iter().position(|(id, _)| *id == target);
    let index = index.unwrap_or_else(|| {
        transforms.push((target, RegionTransform::default()));
        transforms.len() - 1
    });
    &mut transforms[index].1
}

fn motion_displacement(animation: &AnimState, group: &AnimGroupState) -> Option<[f32; 2]> {
    match animation.anim_type {
        AnimationType::Translation => interpolate_translation(animation, group),
        _ => interpolate_path(animation),
    }
}

// Model policy: use the existing eased time and layout axes, not native geometry.
fn interpolate_translation(animation: &AnimState, group: &AnimGroupState) -> Option<[f32; 2]> {
    if animation.duration <= 0.0 {
        return None;
    }
    let elapsed = elapsed_within_order(group, animation.order);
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
