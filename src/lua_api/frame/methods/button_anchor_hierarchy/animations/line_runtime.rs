//! `LineScale` and `LineTranslation` change how a Line region is drawn.
//! Axes, pivot and offset units are INFERRED (`docs/specs/line-geometry.md`).
use super::resolve_anim_target_id;
use super::vertex_color::{animation_progress, elapsed_within_order, order_start};
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimGroupState, AnimState, AnimationType};
use crate::widget::{LinePresentation, WidgetType};

/// Draw the group's Line targets at its current time.
pub(super) fn write_group_line_presentation(sim: &mut SimState, group_id: u64) {
    update_group_lines(sim, group_id, |group, animation, line| {
        // A later order does not change the line before its turn.
        if group.elapsed < order_start(group, animation.order) {
            return;
        }
        let elapsed = elapsed_within_order(group, animation.order);
        let progress = animation_progress(animation, elapsed);
        if animation.anim_type == AnimationType::LineScale {
            line.scale = scale_at(animation, progress);
            line.pivot = pivot_fraction(&animation.origin_point);
        } else {
            line.offset = animation.translation_offset.map(|v| (v * progress) as f32);
        }
    });
}

/// Draw the group's Line targets as set again.
pub(super) fn reset_group_line_presentation(sim: &mut SimState, group_id: u64) {
    update_group_lines(sim, group_id, |_, animation, line| {
        let neutral = LinePresentation::default();
        if animation.anim_type == AnimationType::LineScale {
            (line.scale, line.pivot) = (neutral.scale, neutral.pivot);
        } else {
            line.offset = neutral.offset;
        }
    });
}

fn update_group_lines(
    sim: &mut SimState,
    group_id: u64,
    change: impl Fn(&AnimGroupState, &AnimState, &mut LinePresentation),
) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    let mut updates: Vec<(u64, LinePresentation)> = Vec::new();
    for animation in group.animations.iter().filter(|a| is_line_animation(a)) {
        let target = resolve_anim_target_id(sim, group.owner_frame_id, &animation.target);
        let Some(line) = target.and_then(|id| sim.widgets.get(id)) else {
            continue;
        };
        if line.widget_type != WidgetType::Line {
            continue;
        }
        let index = updates.iter().position(|(id, _)| *id == line.id);
        let index = index.unwrap_or_else(|| {
            updates.push((line.id, line.line_presentation));
            updates.len() - 1
        });
        change(group, animation, &mut updates[index].1);
    }
    for (id, presentation) in updates {
        write_presentation(sim, id, presentation);
    }
}

fn is_line_animation(animation: &AnimState) -> bool {
    matches!(
        animation.anim_type,
        AnimationType::LineScale | AnimationType::LineTranslation
    )
}

fn scale_at(animation: &AnimState, progress: f64) -> [f32; 2] {
    std::array::from_fn(|axis| {
        let from = animation.scale_from[axis];
        (from + (animation.scale_to[axis] - from) * progress) as f32
    })
}

/// `LEFT` origins keep the start point, `RIGHT` origins the end point.
fn pivot_fraction(origin_point: &str) -> f32 {
    if origin_point.ends_with("LEFT") {
        0.0
    } else if origin_point.ends_with("RIGHT") {
        1.0
    } else {
        0.5
    }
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
