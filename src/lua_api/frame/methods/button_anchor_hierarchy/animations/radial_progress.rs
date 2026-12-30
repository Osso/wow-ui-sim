//! Writes the percent of `RadialProgress` animations to their textures.

use super::runtime::{DrawnAnimation, drawn_animations};
use super::sampled_target_id;
use crate::lua_api::SimState;
use crate::lua_api::animation::AnimationType;

/// VERIFIED (answer 258): forward play writes nothing during the start delay.
pub(super) fn apply_group_radial_progress(sim: &mut SimState, group_id: u64) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    let updates: Vec<_> = drawn_animations(group)
        .into_iter()
        .filter(|drawn| drawn.animation.anim_type == AnimationType::RadialProgress)
        .filter(|drawn| group.reverse || !drawn.in_delay)
        .filter_map(|drawn| {
            let target = sampled_target_id(sim, group.owner_frame_id, drawn.animation)?;
            Some((target, current_percent(&drawn)))
        })
        .collect();
    for (target, percent) in updates {
        sim.widgets
            .change_radial_progress(target, |progress| progress.percent = percent);
    }
}

fn current_percent(drawn: &DrawnAnimation) -> f64 {
    let animation = drawn.animation;
    animation.from_percent + (animation.to_percent - animation.from_percent) * drawn.progress
}
