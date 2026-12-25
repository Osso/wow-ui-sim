use super::{resolve_anim_target_id, sampled_target_id};
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimGroupState, AnimState};

/// Start the step of a playing group. The Alpha targets are remembered for the
/// end of the group.
pub(super) fn start_group_step(sim: &mut SimState, group_id: u64) -> bool {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return false;
    };
    if !group.playing || group.paused {
        return false;
    }
    let targets = unique_alpha_targets(&resolve_group_alpha_targets(sim, group));
    let saved_alphas = saved_alphas_for_targets(sim, &targets);
    if let Some(group) = sim.animation_groups.get_mut(&group_id) {
        remember_saved_alphas(group, &saved_alphas);
    }
    true
}

/// Write what the group changes at its current time.
pub(super) fn apply_group_effects(sim: &mut SimState, group_id: u64) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    let targets = resolve_group_alpha_targets(sim, group);
    let alpha_updates =
        collect_group_alpha_updates(group, &unique_alpha_targets(&targets), &targets);
    apply_alpha_updates(sim, &alpha_updates);
    apply_group_flipbook_state(sim, group_id);
    super::vertex_color::write_group_vertex_color_sample(sim, group_id);
    super::apply_group_motion_state(sim, group_id);
}

/// The group reached its end: its effects are removed and it stops.
pub(super) fn finish_playing_group(sim: &mut SimState, group_id: u64) {
    if let Some(group) = sim.animation_groups.get_mut(&group_id) {
        group.playing = false;
        group.paused = false;
        group.done = true;
        group.pending_finish = false;
    }
    apply_group_effects(sim, group_id);
}

/// Publish the playback state after a step.
pub(super) fn settle_group(sim: &mut SimState, group_id: u64) {
    sync_action_bar_busy_for_group(sim, group_id);
    super::refresh_active_animation_group(sim, group_id);
}

pub(crate) fn stop_animation_groups_for_hidden_subtree(
    sim: &mut crate::lua_api::state::SimState,
    root_id: u64,
) {
    let group_ids: Vec<u64> = sim
        .active_animation_groups
        .iter()
        .filter_map(|&group_id| {
            let group = sim.animation_groups.get(&group_id)?;
            let owner_is_hidden = frame_is_in_subtree(&sim.widgets, group.owner_frame_id, root_id);
            (animation_group_needs_stop(group) && owner_is_hidden).then_some(group_id)
        })
        .collect();

    for group_id in group_ids {
        if let Some(group) = sim.animation_groups.get_mut(&group_id) {
            stop_group(group);
        }
        super::apply_group_motion_state(sim, group_id);
        sync_action_bar_busy_for_group(sim, group_id);
        super::refresh_active_animation_group(sim, group_id);
    }
}

fn animation_group_needs_stop(group: &crate::lua_api::animation::AnimGroupState) -> bool {
    group.playing || group.paused || group.pending_finish
}

fn frame_is_in_subtree(
    widgets: &crate::widget::WidgetRegistry,
    frame_id: u64,
    root_id: u64,
) -> bool {
    let mut current_id = Some(frame_id);
    while let Some(frame_id) = current_id {
        if frame_id == root_id {
            return true;
        }
        current_id = widgets.get(frame_id).and_then(|frame| frame.parent_id);
    }
    false
}

pub(super) fn stop_group(group: &mut crate::lua_api::animation::AnimGroupState) {
    group.playing = false;
    group.paused = false;
    group.done = true;
    group.pending_finish = false;
    group.elapsed = 0.0;
    for animation in &mut group.animations {
        animation.reset_time();
    }
}

struct AlphaUpdate {
    target_id: u64,
    pending_alpha: Option<f64>,
    restore_saved_alpha: Option<f32>,
}

struct FlipbookUpdate {
    target: crate::lua_api::animation::AnimationTarget,
    frame_index: u32,
    grid: crate::lua_api::animation::FlipbookGrid,
}

fn saved_alphas_for_targets(
    sim: &crate::lua_api::state::SimState,
    target_ids: &[u64],
) -> std::collections::HashMap<u64, f32> {
    target_ids
        .iter()
        .copied()
        .map(|target_id| {
            let alpha = sim
                .widgets
                .get(target_id)
                .map(|frame| frame.alpha)
                .unwrap_or(1.0);
            (target_id, alpha)
        })
        .collect()
}

fn remember_saved_alphas(
    group: &mut crate::lua_api::animation::AnimGroupState,
    saved_alphas: &std::collections::HashMap<u64, f32>,
) {
    for (&target_id, &saved_alpha) in saved_alphas {
        group.saved_alphas.entry(target_id).or_insert(saved_alpha);
    }
}

fn collect_group_alpha_updates(
    group: &crate::lua_api::animation::AnimGroupState,
    unique_alpha_target_ids: &[u64],
    alpha_target_ids_by_animation: &[Option<u64>],
) -> Vec<AlphaUpdate> {
    unique_alpha_target_ids
        .iter()
        .copied()
        .map(|target_id| group_alpha_update(group, target_id, alpha_target_ids_by_animation))
        .collect()
}

fn group_alpha_update(
    group: &crate::lua_api::animation::AnimGroupState,
    target_id: u64,
    alpha_target_ids_by_animation: &[Option<u64>],
) -> AlphaUpdate {
    let pending_alpha = group_current_alpha_for_target(
        group,
        group.elapsed,
        target_id,
        alpha_target_ids_by_animation,
    );
    let restore_saved_alpha = if !group.playing && group.done && !group.set_to_final_alpha {
        group.saved_alphas.get(&target_id).copied()
    } else {
        None
    };
    AlphaUpdate {
        target_id,
        pending_alpha,
        restore_saved_alpha,
    }
}

fn apply_alpha_updates(sim: &mut SimState, updates: &[AlphaUpdate]) {
    // Alpha writes stay silent: propagate_effective_alpha below marks a frame
    // dirty only when its effective alpha changes, so a pulse under a
    // transparent parent does not force a redraw every tick.
    let mut changed_alpha_targets = Vec::new();
    for alpha_update in updates {
        let mut changed = false;
        if let Some(alpha) = alpha_update.pending_alpha
            && let Some(frame) = sim.widgets.get_mut(alpha_update.target_id)
            && (frame.alpha as f64 - alpha).abs() > f32::EPSILON as f64
        {
            frame.alpha = alpha as f32;
            changed = true;
        }

        if let Some(saved_alpha) = alpha_update.restore_saved_alpha
            && let Some(frame) = sim.widgets.get_mut(alpha_update.target_id)
            && (frame.alpha - saved_alpha).abs() > f32::EPSILON
        {
            frame.alpha = saved_alpha;
            changed = true;
        }

        if changed {
            changed_alpha_targets.push(alpha_update.target_id);
        }
    }

    for target_id in changed_alpha_targets {
        let parent_effective_alpha = sim
            .widgets
            .get(target_id)
            .and_then(|frame| frame.parent_id)
            .and_then(|parent_id| sim.widgets.get(parent_id))
            .map(|parent| parent.effective_alpha)
            .unwrap_or(1.0_f32);
        sim.widgets
            .propagate_effective_alpha(target_id, parent_effective_alpha);
    }
}

fn resolve_group_alpha_targets(
    sim: &crate::lua_api::state::SimState,
    group: &crate::lua_api::animation::AnimGroupState,
) -> Vec<Option<u64>> {
    group
        .animations
        .iter()
        .map(|animation| {
            if !matches!(
                animation.anim_type,
                crate::lua_api::animation::AnimationType::Alpha
            ) {
                return None;
            }
            sampled_target_id(sim, group.owner_frame_id, animation)
        })
        .collect()
}

fn unique_alpha_targets(alpha_targets_by_animation: &[Option<u64>]) -> Vec<u64> {
    let mut seen = std::collections::HashSet::new();
    let mut unique = Vec::new();
    for target_id in alpha_targets_by_animation.iter().flatten().copied() {
        if seen.insert(target_id) {
            unique.push(target_id);
        }
    }
    unique
}

/// Animation indices of each order and how long that order lasts, lowest order
/// first.
fn animations_by_order(
    group: &crate::lua_api::animation::AnimGroupState,
) -> Vec<(f64, Vec<usize>)> {
    let mut orders = std::collections::BTreeMap::<u32, (f64, Vec<usize>)>::new();
    for (index, animation) in group.animations.iter().enumerate() {
        let (duration, indices) = orders.entry(animation.order).or_default();
        *duration = duration.max(animation.total_time());
        indices.push(index);
    }
    orders.into_values().collect()
}

/// The orders as playback passes them and the time that it has spent on them.
fn orders_in_playback_direction(
    group: &crate::lua_api::animation::AnimGroupState,
    elapsed: f64,
) -> (Vec<(f64, Vec<usize>)>, f64) {
    let mut orders = animations_by_order(group);
    if !group.reverse {
        return (orders, elapsed);
    }
    orders.reverse();
    (orders, group.total_duration() - elapsed)
}

fn group_current_alpha_for_target(
    group: &crate::lua_api::animation::AnimGroupState,
    elapsed: f64,
    target_id: u64,
    alpha_targets_by_animation: &[Option<u64>],
) -> Option<f64> {
    // VERIFIED (clean-room 132, 136): orders that the playback has passed keep
    // the value it left them at; orders ahead of it write nothing.
    let (orders, mut remaining) = orders_in_playback_direction(group, elapsed);
    let mut current = None;
    for (order_duration, animation_indices) in orders {
        let finished = remaining > order_duration;
        let played = if finished { f64::INFINITY } else { remaining };
        let within_order = match group.reverse {
            true => (order_duration - played).max(0.0),
            false => played,
        };
        let on_target = animation_indices.into_iter().filter(|&index| {
            alpha_targets_by_animation.get(index).copied().flatten() == Some(target_id)
        });
        current = last_written_alpha(group, on_target, within_order).or(current);
        if !finished {
            break;
        }
        remaining -= order_duration;
    }
    current
}

fn last_written_alpha(
    group: &crate::lua_api::animation::AnimGroupState,
    indices: impl Iterator<Item = usize>,
    within_order: f64,
) -> Option<f64> {
    indices
        .filter_map(|index| {
            current_animation_alpha(&group.animations[index], within_order, group.reverse)
        })
        .last()
}

fn current_animation_alpha(
    animation: &crate::lua_api::animation::AnimState,
    within_order: f64,
    reverse: bool,
) -> Option<f64> {
    if !matches!(
        animation.anim_type,
        crate::lua_api::animation::AnimationType::Alpha
    ) {
        return None;
    }

    let start = animation.start_delay.max(0.0);
    let end = start + animation.duration.max(0.0);
    // VERIFIED (clean-room 157): a reverse delay can keep an order from writing.
    // INFERRED: that delay is what reverse play passes before the active interval.
    if reverse && within_order > end {
        return None;
    }
    let alpha = if within_order <= start {
        animation.from_alpha
    } else if within_order >= end || animation.duration <= 0.0 {
        animation.to_alpha
    } else {
        let progress = ((within_order - start) / animation.duration).clamp(0.0, 1.0);
        animation.from_alpha + (animation.to_alpha - animation.from_alpha) * progress
    };
    Some(alpha)
}

pub(super) fn apply_group_flipbook_state(sim: &mut crate::lua_api::state::SimState, group_id: u64) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    let owner_id = group.owner_frame_id;
    let updates = collect_group_flipbook_updates(group);
    apply_group_flipbook_updates(sim, owner_id, &updates);
}

fn collect_group_flipbook_updates(
    group: &crate::lua_api::animation::AnimGroupState,
) -> Vec<FlipbookUpdate> {
    super::vertex_color::GroupTimeline::new(group)
        .started_animations()
        .into_iter()
        .filter_map(|animation| {
            let target = match super::kept_path_target(animation) {
                Some(kept) => crate::lua_api::animation::AnimationTarget::Object(kept?),
                None => animation.target.clone(),
            };
            flipbook_frame_index(animation).map(|frame_index| FlipbookUpdate {
                target,
                frame_index,
                grid: animation.flipbook,
            })
        })
        .collect()
}

pub(super) fn sync_action_bar_busy_for_group(
    sim: &mut crate::lua_api::state::SimState,
    group_id: u64,
) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    if is_override_action_bar_slideout(sim, group) {
        sim.action_bar_state.busy = group.playing;
    }
}

fn is_override_action_bar_slideout(
    sim: &crate::lua_api::state::SimState,
    group: &crate::lua_api::animation::AnimGroupState,
) -> bool {
    let owner_is_override_bar = sim
        .widgets
        .get(group.owner_frame_id)
        .and_then(|owner| owner.name.as_deref())
        == Some("OverrideActionBar");
    if !owner_is_override_bar {
        return false;
    }

    let Some(group_frame_id) = group.frame_id else {
        return false;
    };
    let owner_child_key_matches = sim
        .widgets
        .get(group.owner_frame_id)
        .and_then(|owner| owner.children_keys.get("slideOut"))
        .copied()
        == Some(group_frame_id);
    let group_parent_key_matches = sim
        .widgets
        .get(group_frame_id)
        .and_then(|frame| frame.parent_key.as_deref())
        == Some("slideOut");
    owner_child_key_matches || group_parent_key_matches
}

fn apply_group_flipbook_updates(
    sim: &mut crate::lua_api::state::SimState,
    owner_id: u64,
    updates: &[FlipbookUpdate],
) {
    for update in updates {
        let Some(target_id) = resolve_anim_target_id(sim, owner_id, &update.target) else {
            continue;
        };
        let Some(frame) = sim.widgets.get_mut_visual(target_id) else {
            continue;
        };
        // VERIFIED (clean-room 136): without an atlas the cells are cut from the
        // whole file, not from the `SetTexCoord` part.
        let base = frame.atlas_tex_coords.unwrap_or((0.0, 1.0, 0.0, 1.0));
        if let Some(tex_coords) = flipbook_tex_coords(
            base,
            update.grid.rows,
            update.grid.columns,
            update.grid.frames,
            update.frame_index,
        ) {
            frame.tex_coords = Some(tex_coords);
            frame.tex_coords_quad = None;
        }
    }
}

fn flipbook_frame_index(animation: &crate::lua_api::animation::AnimState) -> Option<u32> {
    if !matches!(
        animation.anim_type,
        crate::lua_api::animation::AnimationType::FlipBook
    ) {
        return None;
    }
    let frames = animation.flipbook.frames;
    let columns = animation.flipbook.columns;
    let rows = animation.flipbook.rows;
    if frames == 0 || columns == 0 || rows == 0 {
        return None;
    }
    let duration = animation.duration.max(0.0);
    let frame_index = if duration <= 0.0 {
        0
    } else {
        let progress = (animation.elapsed / duration).clamp(0.0, 1.0);
        let candidate = (progress * frames as f64).floor() as u32;
        candidate.min(frames.saturating_sub(1))
    };
    Some(frame_index)
}

fn flipbook_tex_coords(
    base: (f32, f32, f32, f32),
    rows: u32,
    columns: u32,
    frames: u32,
    frame_index: u32,
) -> Option<(f32, f32, f32, f32)> {
    let (al, ar, at, ab) = base;
    if rows == 0 || columns == 0 || frames == 0 {
        return None;
    }
    let frame_index = frame_index.min(frames.saturating_sub(1));
    let row = frame_index / columns;
    if row >= rows {
        return None;
    }
    let col = frame_index % columns;
    let width = (ar - al) / columns as f32;
    let height = (ab - at) / rows as f32;
    let left = al + col as f32 * width;
    let right = left + width;
    let top = at + row as f32 * height;
    let bottom = top + height;
    Some((left, right, top, bottom))
}

/// An order and the group times at which it begins and ends.
pub(super) struct OrderSpan {
    pub(super) order: u32,
    pub(super) begin: f64,
    pub(super) end: f64,
    indices: Vec<usize>,
}

impl OrderSpan {
    pub(super) fn unfinished(&self, group: &AnimGroupState) -> Vec<usize> {
        let indices = self.indices.iter().copied();
        indices
            .filter(|&index| !group.animations[index].finished)
            .collect()
    }
}

/// The orders as playback passes them.
pub(super) fn playback_orders(group: &AnimGroupState) -> Vec<OrderSpan> {
    let mut begin = 0.0;
    let mut orders: Vec<OrderSpan> = animations_by_order(group)
        .into_iter()
        .map(|(duration, indices)| {
            let order = group.animations[indices[0]].order;
            let span = OrderSpan {
                order,
                begin,
                end: begin + duration,
                indices,
            };
            begin = span.end;
            span
        })
        .collect();
    if group.reverse {
        orders.reverse();
    }
    orders
}

/// VERIFIED (clean-room 136): every order takes its timer from the group time,
/// so a new cycle sets all of them back. An order that playback has only
/// reached is not finished, also when it has no length.
pub(super) fn place_animations(group: &mut AnimGroupState) {
    let (elapsed, reverse) = (group.elapsed, group.reverse);
    for span in playback_orders(group) {
        let within_order = (elapsed - span.begin).clamp(0.0, span.end - span.begin);
        for index in span.indices {
            let animation = &mut group.animations[index];
            animation.finished = match reverse {
                true => elapsed < span.end && elapsed <= span.begin,
                false => elapsed > span.begin && elapsed - span.begin >= animation.total_time(),
            };
            set_animation_time(animation, within_order, reverse);
        }
    }
}

/// Store the values that the getters return.
///
/// VERIFIED (clean-room 257): both progress values are stored, and a finished
/// animation keeps 1, or 0 in reverse.
pub(super) fn set_animation_time(animation: &mut AnimState, within_order: f64, reverse: bool) {
    let start = animation.start_delay.max(0.0);
    let duration = animation.duration.max(0.0);
    animation.elapsed = (within_order - start).clamp(0.0, duration);
    animation.progress = if animation.finished {
        f64::from(u8::from(!reverse))
    } else if duration > 0.0 {
        animation.elapsed / duration
    } else {
        f64::from(u8::from(within_order > start))
    };
    animation.smooth_progress =
        super::vertex_color::smooth_progress(animation.progress, &animation.smoothing);
}
