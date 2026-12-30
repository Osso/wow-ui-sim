//! Writes the percent of `RadialProgress` animations to their textures.

use super::sampled_target_id;
use super::vertex_color::{GroupTimeline, animation_progress};
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimState, AnimationType};

pub(super) fn apply_group_radial_progress(sim: &mut SimState, group_id: u64) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    let is_radial = |animation: &&AnimState| animation.anim_type == AnimationType::RadialProgress;
    if !group
        .animations
        .iter()
        .any(|animation| is_radial(&animation))
    {
        return;
    }
    let timeline = GroupTimeline::new(group);
    let updates: Vec<_> = timeline
        .started_animations()
        .into_iter()
        .filter(is_radial)
        .filter_map(|animation| {
            let percent = current_percent(&timeline, animation)?;
            let target = sampled_target_id(sim, group.owner_frame_id, animation)?;
            Some((target, percent))
        })
        .collect();
    for (target, percent) in updates {
        sim.widgets
            .change_radial_progress(target, |progress| progress.percent = percent);
    }
}

/// VERIFIED (answer 258): the smooth progress counts, and forward play writes nothing
/// during the start delay.
fn current_percent(timeline: &GroupTimeline, animation: &AnimState) -> Option<f64> {
    let group = timeline.group;
    let progress = if group.done && !group.playing && !group.reverse {
        1.0
    } else {
        let elapsed = timeline.elapsed_within_order(animation.order);
        if !group.reverse && elapsed < animation.start_delay {
            return None;
        }
        animation_progress(animation, elapsed)
    };
    Some(animation.from_percent + (animation.to_percent - animation.from_percent) * progress)
}
