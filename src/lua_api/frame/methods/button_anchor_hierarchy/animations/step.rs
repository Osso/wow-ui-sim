//! The step that every playing group makes in each frame.
//!
//! VERIFIED (clean-room 257): the group step stores the new progress. Then each
//! animation of the current order in turn calls `OnUpdate`, draws its effect
//! and calls `OnFinished` when it is done. An order that ends gives the rest of
//! the frame to the next one, which calls `OnPlay` first. `OnUpdate` of the
//! group follows once, before the group ends.
use super::runtime::{
    OrderSpan, apply_group_effects, finish_playing_group, rewind, running_span, settle_group,
    start_group_step, store_progress,
};
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimGroupState, AnimPhase, AnimState, LoopType};
use crate::lua_api::env_events::fire_script_handler_state;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::{dispatch_animation_on_update, get_scripts_for_dispatch};
use rilua::Val;
use rilua::vm::state::LuaState;

/// VERIFIED (clean-room 257): the longest time of one step, in seconds.
const LONGEST_STEP: f64 = 60.0;
/// VERIFIED (clean-room 257): a shorter rest does not start another pass.
const SHORTEST_REST: f64 = 0.0001;

pub(crate) fn advance_animation_groups(
    env: &crate::lua_api::env::WowLuaEnv,
    elapsed: f64,
) -> crate::Result<()> {
    use rilua::LuaApiMut;
    advance_animation_groups_state(env.rilua_mut().state_mut(), elapsed)
}

pub(crate) fn advance_animation_groups_state(
    state: &mut LuaState,
    elapsed: f64,
) -> crate::Result<()> {
    let mut group_ids: Vec<u64> = borrow_state(state)?
        .active_animation_groups
        .iter()
        .copied()
        .collect();
    group_ids.sort_unstable();
    for group_id in group_ids {
        step_group(state, group_id, elapsed)?;
    }
    Ok(())
}

fn step_group(state: &mut LuaState, group_id: u64, elapsed: f64) -> crate::Result<()> {
    if !start_group_step(&mut *borrow_state_mut(state)?, group_id) {
        return run_group_update(state, group_id, elapsed);
    }
    run_passes(state, group_id, elapsed.clamp(0.0, LONGEST_STEP))?;
    run_group_update(state, group_id, elapsed)?;
    if finish_or_settle(state, group_id)? {
        fire_group_script(state, group_id, "OnFinished", Vec::new())?;
    }
    Ok(())
}

/// The part of `Play` after `OnPlay` of the group: the running order starts and
/// the group makes one step with the offset as its time.
///
/// VERIFIED (clean-room 257, 258 and 263): also after a pause.
pub(super) fn start_playback(
    state: &mut LuaState,
    group_id: u64,
    offset: f64,
) -> crate::Result<()> {
    run_order_play(state, group_id)?;
    if let Some(group) = borrow_state_mut(state)?.animation_groups.get_mut(&group_id) {
        group.starting = false;
    }
    step_group(state, group_id, offset.max(0.0))
}

/// Play orders until the time of the frame is used.
fn run_passes(state: &mut LuaState, group_id: u64, elapsed: f64) -> crate::Result<()> {
    let mut rest = elapsed;
    let mut cycle_time = 0.0;
    loop {
        let Some(pass) = advance_running_order(&mut *borrow_state_mut(state)?, group_id, rest)
        else {
            break;
        };
        run_animation_scripts(state, group_id, &pass, rest)?;
        rest -= pass.used;
        cycle_time += pass.used;
        let next = finish_pass(&mut *borrow_state_mut(state)?, group_id);
        if matches!(next, Next::Nothing) {
            break;
        }
        // Scripts that stop every animation of a loop leave no time to use.
        let is_idle_cycle = matches!(next, Next::Loop { .. }) && cycle_time <= 0.0;
        if let Next::Loop { reverse } = next {
            cycle_time = 0.0;
            run_loop_script(state, group_id, reverse)?;
        }
        resolve_new_order_targets(state, group_id)?;
        run_order_play(state, group_id)?;
        if rest <= SHORTEST_REST || is_idle_cycle {
            break;
        }
    }
    Ok(())
}

/// What one order did with a part of the frame.
struct Pass {
    /// Whether the group was paused inside a start script, see
    /// [`AnimGroupState::advances`].
    paused: bool,
    /// The animations of the order that moved, and whether the pass ended them.
    moved: Vec<(u64, AnimPhase)>,
    /// The part of the frame that the order used, in seconds.
    used: f64,
}

/// VERIFIED (clean-room 263): a stopped animation counts as done for its order.
fn advance_running_order(sim: &mut SimState, group_id: u64, rest: f64) -> Option<Pass> {
    let group = active_group(sim, group_id)?;
    let (paused, reverse) = (group.paused, group.reverse);
    let speed = group.speed_multiplier.max(0.0);
    let span = running_span(group);
    let started = span
        .as_ref()
        .map(|span| span.in_phase(group, AnimPhase::Started))
        .unwrap_or_default();
    if paused && started.is_empty() {
        return None;
    }
    let left = started
        .iter()
        .map(|&i| group.animations[i].time_left(reverse));
    let time = (rest * speed).min(left.fold(0.0, f64::max));
    let moved = move_animations(group, started, rest * speed);
    if let Some(span) = span {
        move_group_time(group, &span, time);
    }
    let used = match speed > 0.0 {
        true => (time / speed).min(rest),
        false => rest,
    };
    Some(Pass {
        paused,
        moved,
        used,
    })
}

/// VERIFIED (clean-room 265): each animation gets the whole rest of the frame.
fn move_animations(
    group: &mut AnimGroupState,
    started: Vec<usize>,
    time: f64,
) -> Vec<(u64, AnimPhase)> {
    let reverse = group.reverse;
    let mut moved = Vec::with_capacity(started.len());
    for index in started {
        let animation = &mut group.animations[index];
        animation.advance(time, reverse);
        store_progress(animation, reverse);
        moved.push((animation.object_id, animation.phase));
    }
    moved
}

/// The group time stays inside its order and is exact when the order is done.
fn move_group_time(group: &mut AnimGroupState, span: &OrderSpan, time: f64) {
    group.elapsed = match (order_is_done(group), group.reverse) {
        (true, true) => span.begin,
        (true, false) => span.end,
        (false, true) => (group.elapsed - time).max(span.begin),
        (false, false) => (group.elapsed + time).min(span.end),
    };
}

fn active_group(sim: &mut SimState, group_id: u64) -> Option<&mut AnimGroupState> {
    let group = sim.animation_groups.get_mut(&group_id)?;
    group.is_active().then_some(group)
}

fn order_is_done(group: &AnimGroupState) -> bool {
    let mut running = group.in_running_order();
    !running.any(|animation| matches!(animation.phase, AnimPhase::Started | AnimPhase::Paused))
}

fn run_animation_scripts(
    state: &mut LuaState,
    group_id: u64,
    pass: &Pass,
    rest: f64,
) -> crate::Result<()> {
    for &(animation_id, phase) in &pass.moved {
        if still_moves(state, group_id, pass, animation_id, phase)? {
            run_animation_update(state, animation_id, rest)?;
        }
        if phase == AnimPhase::Finished && still_moves(state, group_id, pass, animation_id, phase)?
        {
            run_animation_finished(state, group_id, animation_id)?;
        }
    }
    Ok(())
}

/// Whether no script of this pass paused, stopped or restarted the animation.
fn still_moves(
    state: &LuaState,
    group_id: u64,
    pass: &Pass,
    animation_id: u64,
    phase: AnimPhase,
) -> crate::Result<bool> {
    let mut sim = borrow_state_mut(state)?;
    let is_same_playback =
        active_group(&mut sim, group_id).is_some_and(|group| group.paused == pass.paused);
    let animation = animation_of(&mut sim, animation_id);
    Ok(is_same_playback && animation.is_some_and(|animation| animation.phase == phase))
}

pub(super) fn animation_of(sim: &mut SimState, animation_id: u64) -> Option<&mut AnimState> {
    let (group_id, index) = *sim.anim_frame_to_anim.get(&animation_id)?;
    let group = sim.animation_groups.get_mut(&group_id)?;
    group.animations.get_mut(index)
}

/// VERIFIED (clean-room 257): the argument is the time that remains when the
/// order starts, also in a start delay.
fn run_animation_update(state: &mut LuaState, animation_id: u64, rest: f64) -> crate::Result<()> {
    let scripted = borrow_state(state)?
        .on_update_animations
        .contains(&animation_id);
    if scripted {
        dispatch_animation_on_update(state, animation_id, rest)?;
    }
    Ok(())
}

/// The script sees the last effect of its animation.
fn run_animation_finished(
    state: &mut LuaState,
    group_id: u64,
    animation_id: u64,
) -> crate::Result<()> {
    if get_scripts_for_dispatch(state, animation_id, "OnFinished").is_empty() {
        return Ok(());
    }
    apply_group_effects(&mut *borrow_state_mut(state)?, group_id);
    fire_script_handler_state(state, animation_id, "OnFinished", Vec::new())
}

/// VERIFIED (clean-room 257 and 263): the animations of an order call `OnPlay`
/// when the order starts, in each loop. After a pause all that are not started
/// call it, so one that had finished before calls `OnFinished` again. No time
/// is written (VERIFIED, clean-room 267).
fn run_order_play(state: &mut LuaState, group_id: u64) -> crate::Result<()> {
    let order: Vec<u64> = {
        let sim = borrow_state(state)?;
        let group = sim.animation_groups.get(&group_id);
        let animations = group.into_iter().flat_map(AnimGroupState::in_running_order);
        animations.map(|animation| animation.object_id).collect()
    };
    for animation_id in order {
        if !may_start_animations(&mut *borrow_state_mut(state)?, group_id) {
            break;
        }
        start_animation(state, animation_id)?;
    }
    Ok(())
}

/// VERIFIED (clean-room 263): a pause inside a start script leaves the started
/// animations moving. INFERRED: the other ones of the order start too.
fn may_start_animations(sim: &mut SimState, group_id: u64) -> bool {
    active_group(sim, group_id).is_some_and(|group| group.playing || group.starting)
}

pub(super) fn start_animation(state: &mut LuaState, animation_id: u64) -> crate::Result<()> {
    let starts = {
        let mut sim = borrow_state_mut(state)?;
        let animation = animation_of(&mut sim, animation_id);
        animation.is_some_and(|animation| {
            std::mem::replace(&mut animation.phase, AnimPhase::Started) != AnimPhase::Started
        })
    };
    if starts {
        fire_script_handler_state(state, animation_id, "OnPlay", Vec::new())?;
    }
    Ok(())
}

/// VERIFIED (clean-room 257): the argument is the direction of the new loop.
fn run_loop_script(state: &mut LuaState, group_id: u64, reverse: bool) -> crate::Result<()> {
    let direction = match reverse {
        true => "REVERSE",
        false => "FORWARD",
    };
    let direction = create_string(state, direction);
    fire_group_script(state, group_id, "OnLoop", vec![direction])
}

enum Next {
    Nothing,
    Order,
    /// `reverse` is the direction of the new loop.
    Loop {
        reverse: bool,
    },
}

/// Draw the pass and start what follows a completed order.
fn finish_pass(sim: &mut SimState, group_id: u64) -> Next {
    if active_group(sim, group_id).is_none() {
        return Next::Nothing;
    }
    apply_group_effects(sim, group_id);
    let Some(group) = active_group(sim, group_id) else {
        return Next::Nothing;
    };
    if group.paused || !order_is_done(group) {
        return Next::Nothing;
    }
    if let Some(next) = group.next_order() {
        group.running_order = Some(next);
        return Next::Order;
    }
    if group_ends(group) {
        return Next::Nothing;
    }
    start_loop(group);
    Next::Loop {
        reverse: group.reverse,
    }
}

/// Whether the group ends after its last order.
fn group_ends(group: &AnimGroupState) -> bool {
    group.pending_finish || group.looping == LoopType::None || group.total_duration() <= 0.0
}

fn start_loop(group: &mut AnimGroupState) {
    if group.looping == LoopType::Bounce {
        group.reverse = !group.reverse;
    }
    rewind(group);
}

/// A new order reads the key paths again.
fn resolve_new_order_targets(state: &mut LuaState, group_id: u64) -> crate::Result<()> {
    let Some(frame_id) = group_frame_id(&*borrow_state(state)?, group_id) else {
        return Ok(());
    };
    super::refresh_target_paths(state, frame_id)?;
    super::cache_path_targets(&mut *borrow_state_mut(state)?, group_id);
    Ok(())
}

pub(super) fn group_frame_id(sim: &SimState, group_id: u64) -> Option<u64> {
    sim.animation_groups.get(&group_id)?.frame_id
}

/// VERIFIED (clean-room 257): the argument is the whole frame time, and a
/// paused group gets the call in each frame.
fn run_group_update(state: &mut LuaState, group_id: u64, elapsed: f64) -> crate::Result<()> {
    let frame_id = {
        let sim = borrow_state(state)?;
        sim.animation_groups
            .get(&group_id)
            .filter(|group| group.is_active())
            .and_then(|group| group.frame_id)
            .filter(|id| sim.on_update_animations.contains(id))
    };
    if let Some(frame_id) = frame_id {
        dispatch_animation_on_update(state, frame_id, elapsed)?;
    }
    Ok(())
}

/// Returns whether the group finished.
fn finish_or_settle(state: &LuaState, group_id: u64) -> crate::Result<bool> {
    let mut sim = borrow_state_mut(state)?;
    let finished = active_group(&mut sim, group_id).is_some_and(|group| {
        group.playing && order_is_done(group) && group.next_order().is_none() && group_ends(group)
    });
    if finished {
        finish_playing_group(&mut sim, group_id);
    }
    settle_group(&mut sim, group_id);
    Ok(finished)
}

pub(super) fn fire_group_script(
    state: &mut LuaState,
    group_id: u64,
    name: &str,
    arguments: Vec<Val>,
) -> crate::Result<()> {
    let frame_id = group_frame_id(&*borrow_state(state)?, group_id);
    match frame_id {
        Some(frame_id) => fire_script_handler_state(state, frame_id, name, arguments),
        None => Ok(()),
    }
}
