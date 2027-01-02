use super::{resolve_anim_target_id, sampled_target_id};
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimGroupState, AnimPhase, AnimState, AnimationType};

/// Start the step of a group that moves. The Alpha targets are remembered for the
/// end of the group.
pub(super) fn start_group_step(sim: &mut SimState, group_id: u64) -> bool {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return false;
    };
    if !group.playing && !(group.paused && group.advances()) {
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
    // Each writer sorts the orders of the group again, so only the needed ones run.
    let has_flipbook = group.has_type(AnimationType::FlipBook);
    let has_vertex_color = group.has_type(AnimationType::VertexColor);
    let has_radial_progress = group.has_type(AnimationType::RadialProgress);
    apply_alpha_updates(sim, &alpha_updates);
    if has_flipbook {
        apply_group_flipbook_state(sim, group_id);
    }
    if has_vertex_color {
        super::vertex_color::write_group_vertex_color_sample(sim, group_id);
    }
    if has_radial_progress {
        super::apply_group_radial_progress(sim, group_id);
    }
    super::apply_group_motion_state(sim, group_id);
}

/// The group reached its end: its effects are removed and it stops.
pub(super) fn finish_playing_group(sim: &mut SimState, group_id: u64) {
    if let Some(group) = sim.animation_groups.get_mut(&group_id) {
        group.playing = false;
        group.paused = false;
        group.done = true;
        group.stop_requested = false;
        group.pending_finish = false;
    }
    apply_group_effects(sim, group_id);
    forget_saved_alphas(sim, group_id);
}

/// The next `Play` takes the alpha that the targets have then.
fn forget_saved_alphas(sim: &mut SimState, group_id: u64) {
    if let Some(group) = sim.animation_groups.get_mut(&group_id) {
        group.saved_alphas.clear();
    }
}

/// `Stop` of a group with alpha changes gives the targets the alpha that they had at `Play`
/// (INFERRED).
pub(super) fn remove_alpha_changes(sim: &mut SimState, group_id: u64) {
    let group = sim.animation_groups.get(&group_id);
    if group.is_some_and(AnimGroupState::changes_alpha) {
        apply_group_effects(sim, group_id);
        forget_saved_alphas(sim, group_id);
    }
}

/// Publish the playback state after a step.
pub(super) fn settle_group(sim: &mut SimState, group_id: u64) {
    sync_action_bar_busy_for_group(sim, group_id);
    super::refresh_active_animation_group(sim, group_id);
}

/// The state after `OnStop` of the animations. An order that was not reached
/// keeps its progress: 0, or 1 in reverse (VERIFIED, clean-room 257 and 263).
pub(super) fn clear_playback(group: &mut AnimGroupState) {
    group.playing = false;
    group.paused = false;
    group.done = true;
    group.starting = false;
    group.stop_requested = false;
    group.pending_finish = false;
    group.running_order = None;
    group.elapsed = 0.0;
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
    let pending_alpha = current_alpha_of(group, target_id, alpha_target_ids_by_animation);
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

/// VERIFIED (clean-room 132, 136): orders that the playback has passed keep the
/// value it left them at; orders ahead of it write nothing.
/// INFERRED: the changes of Wrath add up on the alpha at `Play`, and only their sum is
/// limited to 0 and 1.
fn current_alpha_of(
    group: &AnimGroupState,
    target_id: u64,
    targets_by_animation: &[Option<u64>],
) -> Option<f64> {
    let writes = |drawn: &DrawnAnimation| {
        targets_by_animation[drawn.index] == Some(target_id) && !drawn.in_delay
    };
    let base = group.saved_alphas.get(&target_id).copied().unwrap_or(1.0);
    let step = |alpha: Option<f64>, drawn: DrawnAnimation| {
        let animation = drawn.animation;
        Some(match animation.alpha_change {
            Some(change) => alpha.unwrap_or(f64::from(base)) + change * drawn.progress,
            None => {
                let change = animation.to_alpha - animation.from_alpha;
                animation.from_alpha + change * drawn.progress
            }
        })
    };
    let drawn = drawn_animations(group).into_iter().filter(writes);
    let alpha = drawn.fold(None, step)?;
    Some(if group.changes_alpha() {
        alpha.clamp(0.0, 1.0)
    } else {
        alpha
    })
}

fn apply_group_flipbook_state(sim: &mut crate::lua_api::state::SimState, group_id: u64) {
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
    drawn_animations(group)
        .into_iter()
        .filter_map(|drawn| {
            let animation = drawn.animation;
            let target = match super::kept_path_target(animation) {
                Some(kept) => crate::lua_api::animation::AnimationTarget::Object(kept?),
                None => animation.target.clone(),
            };
            flipbook_frame_index(&drawn).map(|frame_index| FlipbookUpdate {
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
        // VERIFIED (clean-room 136): without an atlas the cells are cut from the
        // whole file, not from the `SetTexCoord` part. With one, from its entry.
        if let Some(tex_coords) = flipbook_tex_coords(
            (0.0, 1.0, 0.0, 1.0),
            update.grid.rows,
            update.grid.columns,
            update.grid.frames,
            update.frame_index,
        ) {
            write_flipbook_cell(sim, target_id, tex_coords);
        }
    }
}

/// Most steps stay on the cell of the step before.
fn write_flipbook_cell(sim: &mut SimState, target_id: u64, cell: (f32, f32, f32, f32)) {
    let Some(frame) = sim.widgets.get_mut(target_id) else {
        return;
    };
    if frame.tex_coords == Some(cell) && frame.tex_coords_quad.is_none() {
        return;
    }
    frame.tex_coords = Some(cell);
    frame.tex_coords_quad = None;
    sim.widgets.mark_dirty_if_drawn(target_id);
}

fn flipbook_frame_index(drawn: &DrawnAnimation) -> Option<u32> {
    let animation = drawn.animation;
    if !matches!(
        animation.anim_type,
        crate::lua_api::animation::AnimationType::FlipBook
    ) {
        return None;
    }
    let frames = animation.flipbook.frames;
    let columns = animation.flipbook.columns;
    let rows = animation.flipbook.rows;
    if drawn.in_delay || frames == 0 || columns == 0 || rows == 0 {
        return None;
    }
    let frame_index = (drawn.progress * f64::from(frames)).floor() as u32;
    Some(frame_index.min(frames - 1))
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

/// The animations of an order and the group times at which it begins and ends.
pub(super) struct OrderSpan {
    pub(super) begin: f64,
    pub(super) end: f64,
    indices: Vec<usize>,
}

impl OrderSpan {
    pub(super) fn in_phase(&self, group: &AnimGroupState, phase: AnimPhase) -> Vec<usize> {
        let indices = self.indices.iter().copied();
        indices
            .filter(|&index| group.animations[index].phase == phase)
            .collect()
    }
}

pub(super) fn running_span(group: &AnimGroupState) -> Option<OrderSpan> {
    let mut orders = playback_orders(group);
    let position = running_position(group, orders.len())?;
    Some(orders.swap_remove(position))
}

/// The place of the running order in [`playback_orders`].
fn running_position(group: &AnimGroupState, count: usize) -> Option<usize> {
    let index = group.running_order.filter(|&index| index < count)?;
    Some(match group.reverse {
        true => count - 1 - index,
        false => index,
    })
}

/// The orders as playback passes them.
pub(super) fn playback_orders(group: &AnimGroupState) -> Vec<OrderSpan> {
    let mut begin = 0.0;
    let mut orders: Vec<OrderSpan> = animations_by_order(group)
        .into_iter()
        .map(|(duration, indices)| {
            let span = OrderSpan {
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

/// An animation and the smooth progress that it draws.
pub(super) struct DrawnAnimation<'a> {
    pub(super) animation: &'a AnimState,
    pub(super) index: usize,
    pub(super) progress: f64,
    /// Whether it is still in the delay before its change.
    pub(super) in_delay: bool,
}

/// Animations that apply to their targets, in the order of playback. The order
/// that plays comes last: its changes are the current ones.
///
/// VERIFIED (clean-room 132): in forward play a later order applies nothing
/// while an earlier one plays.
/// VERIFIED (clean-room 136): reverse play starts at the highest order, and a
/// lower order applies nothing.
/// VERIFIED (clean-room 263): a stopped animation of the running order applies
/// nothing. VERIFIED (clean-room 258): a finished one applies the end value of
/// the present direction.
pub(super) fn drawn_animations(group: &AnimGroupState) -> Vec<DrawnAnimation<'_>> {
    let orders = playback_orders(group);
    let Some(running) = running_position(group, orders.len()) else {
        return Vec::new();
    };
    let mut drawn = Vec::new();
    for (position, span) in orders.into_iter().enumerate().take(running + 1) {
        let of_order = span.indices.into_iter();
        if position < running {
            drawn.extend(of_order.map(|index| draw_end(group, index)));
        } else {
            drawn.extend(of_order.filter_map(|index| draw_current(group, index)));
        }
    }
    drawn
}

/// VERIFIED (clean-room 267): an order that playback has passed applies the end
/// values in each state of its animations, also when it never played.
fn draw_end(group: &AnimGroupState, index: usize) -> DrawnAnimation<'_> {
    DrawnAnimation {
        animation: &group.animations[index],
        index,
        progress: f64::from(u8::from(!group.reverse)),
        in_delay: false,
    }
}

fn draw_current(group: &AnimGroupState, index: usize) -> Option<DrawnAnimation<'_>> {
    let animation = &group.animations[index];
    match animation.phase {
        AnimPhase::Stopped => None,
        AnimPhase::Finished => Some(draw_end(group, index)),
        AnimPhase::Started | AnimPhase::Paused => Some(DrawnAnimation {
            animation,
            index,
            progress: animation.smooth_progress,
            in_delay: animation.in_delay,
        }),
    }
}

/// Set the group back to the start of its first order, which starts next.
///
/// VERIFIED (clean-room 136): a new cycle sets the timer, progress and state of
/// all orders back; reverse play starts with every animation at its end.
/// VERIFIED (clean-room 265): that end is its own total time, also when another
/// animation of its order is longer.
pub(super) fn rewind(group: &mut AnimGroupState) {
    let orders = playback_orders(group);
    group.running_order = None;
    group.running_order = group.next_order();
    group.elapsed = match group.reverse {
        true => orders.first().map_or(0.0, |span| span.end),
        false => 0.0,
    };
    for animation in &mut group.animations {
        animation.phase = AnimPhase::Stopped;
        animation.clock = match group.reverse {
            true => animation.total_time(),
            false => 0.0,
        };
        store_progress(animation, group.reverse);
    }
}

/// Store the values that the getters return.
///
/// VERIFIED (clean-room 257): both progress values are stored, and a finished
/// animation keeps 1, or 0 in reverse.
pub(super) fn store_progress(animation: &mut AnimState, reverse: bool) {
    let within_order = animation.clock;
    let start = animation.start_delay.max(0.0);
    let duration = animation.duration.max(0.0);
    animation.in_delay = match reverse {
        true => within_order > start + duration,
        false => within_order < start,
    };
    animation.progress = if animation.phase == AnimPhase::Finished {
        f64::from(u8::from(!reverse))
    } else if duration > 0.0 {
        ((within_order - start) / duration).clamp(0.0, 1.0)
    } else if reverse {
        f64::from(u8::from(within_order >= start))
    } else {
        f64::from(u8::from(within_order > start))
    };
    animation.smooth_progress = smooth_progress(animation.progress, &animation.smoothing);
}

/// VERIFIED (clean-room 257): the curves of `SetSmoothing`.
fn smooth_progress(progress: f64, smoothing: &str) -> f64 {
    use std::f64::consts::{FRAC_PI_2, PI};
    match smoothing {
        // INFERRED (clean-room 265): each curve ends at 1. The cosine of PI / 2 is not exactly 0.
        _ if progress >= 1.0 => 1.0,
        "IN" => 1.0 - (progress * FRAC_PI_2).cos(),
        "OUT" => (progress * FRAC_PI_2).sin(),
        "IN_OUT" | "OUT_IN" => 0.5 - 0.5 * (progress * PI).cos(),
        _ => progress,
    }
}
