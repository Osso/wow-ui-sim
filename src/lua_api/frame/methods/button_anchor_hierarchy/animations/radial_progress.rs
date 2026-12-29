//! Writes the percent of `RadialProgress` animations to their textures.

use super::runtime::started_animations;
use super::sampled_target_id;
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimState, AnimationType};

/// VERIFIED (answer 258): forward play writes nothing during the start delay.
pub(super) fn apply_group_radial_progress(sim: &mut SimState, group_id: u64) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    let updates: Vec<_> = started_animations(group)
        .into_iter()
        .filter(|animation| animation.anim_type == AnimationType::RadialProgress)
        .filter(|animation| group.reverse || !animation.in_delay)
        .filter_map(|animation| {
            let target = sampled_target_id(sim, group.owner_frame_id, animation)?;
            Some((target, current_percent(animation)))
        })
        .collect();
    for (target, percent) in updates {
        sim.widgets
            .change_radial_progress(target, |progress| progress.percent = percent);
    }
}

fn current_percent(animation: &AnimState) -> f64 {
    animation.from_percent
        + (animation.to_percent - animation.from_percent) * animation.smooth_progress
}
