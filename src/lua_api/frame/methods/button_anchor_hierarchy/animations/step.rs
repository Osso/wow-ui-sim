//! The step that every playing group makes in each frame.
//!
//! VERIFIED (clean-room 257): the group step stores the new progress. Then each
//! animation of the current order in turn calls `OnUpdate`, draws its effect
//! and calls `OnFinished` when it is done. An order that ends gives the rest of
//! the frame to the next one, which calls `OnPlay` first. `OnUpdate` of the
//! group follows once, before the group ends.
use super::runtime::{
    apply_group_effects, finish_playing_group, place_animations, playback_orders,
    set_animation_time, settle_group, start_group_step,
};
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimGroupState, LoopType};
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

/// The part of `Play` after `OnPlay` of the group: the first order starts and
/// the group makes one step with the offset as its time.
///
/// VERIFIED (clean-room 257 and 258). INFERRED: a resumed order does not call
/// `OnPlay` of its animations again.
pub(super) fn start_playback(
    state: &mut LuaState,
    group_id: u64,
    offset: f64,
    resumed: bool,
) -> crate::Result<()> {
    if !resumed {
        run_order_play(state, group_id)?;
    }
    step_group(state, group_id, offset.max(0.0))
}

/// Play orders until the time of the frame is used.
fn run_passes(state: &mut LuaState, group_id: u64, elapsed: f64) -> crate::Result<()> {
    let mut rest = elapsed;
    loop {
        let Some(pass) = advance_current_order(&mut *borrow_state_mut(state)?, group_id, rest)
        else {
            break;
        };
        run_animation_scripts(state, group_id, &pass, rest)?;
        rest -= pass.used;
        let next = finish_pass(&mut *borrow_state_mut(state)?, group_id, pass.order);
        match next {
            Next::Nothing => break,
            Next::Order => {}
            Next::Loop { reverse } => run_loop_script(state, group_id, reverse)?,
        }
        resolve_new_order_targets(state, group_id)?;
        run_order_play(state, group_id)?;
        if rest <= SHORTEST_REST {
            break;
        }
    }
    Ok(())
}

/// What one order did with a part of the frame.
struct Pass {
    order: u32,
    /// The animations of the order that were not done before the pass, and
    /// whether the pass ended them.
    running: Vec<(u64, bool)>,
    /// The part of the frame that the order used, in seconds.
    used: f64,
}

fn advance_current_order(sim: &mut SimState, group_id: u64, rest: f64) -> Option<Pass> {
    let group = playing_group(sim, group_id)?;
    let current = current_order(group)?;
    let speed = group.speed_multiplier.max(0.0);
    let (begin, end) = (current.begin, current.end);
    let from = group.elapsed;
    group.elapsed = match group.reverse {
        true => (from - rest * speed).max(begin),
        false => (from + rest * speed).min(end),
    };
    let used = match speed > 0.0 {
        true => ((group.elapsed - from).abs() / speed).min(rest),
        false => rest,
    };
    let within_order = (group.elapsed - begin).max(0.0);
    let reverse = group.reverse;
    let mut running = Vec::new();
    for index in current.unfinished(group) {
        let animation = &mut group.animations[index];
        animation.finished = match reverse {
            true => within_order <= 0.0,
            // The sum that made the end of the order, so rounding cannot differ.
            false => group.elapsed >= begin + animation.total_time(),
        };
        set_animation_time(animation, within_order, reverse);
        running.push((animation.object_id, animation.finished));
    }
    Some(Pass {
        order: current.order,
        running,
        used,
    })
}

fn playing_group(sim: &mut SimState, group_id: u64) -> Option<&mut AnimGroupState> {
    let group = sim.animation_groups.get_mut(&group_id)?;
    (group.playing && !group.paused).then_some(group)
}

fn current_order(group: &AnimGroupState) -> Option<super::runtime::OrderSpan> {
    playback_orders(group)
        .into_iter()
        .find(|order| !order.unfinished(group).is_empty())
}

fn run_animation_scripts(
    state: &mut LuaState,
    group_id: u64,
    pass: &Pass,
    rest: f64,
) -> crate::Result<()> {
    for &(animation_id, finished) in &pass.running {
        run_animation_update(state, group_id, animation_id, rest)?;
        if finished {
            run_animation_finished(state, group_id, animation_id)?;
        }
    }
    Ok(())
}

/// VERIFIED (clean-room 257): the argument is the time that remains when the
/// order starts, also in a start delay.
fn run_animation_update(
    state: &mut LuaState,
    group_id: u64,
    animation_id: u64,
    rest: f64,
) -> crate::Result<()> {
    let scripted = {
        let mut sim = borrow_state_mut(state)?;
        sim.on_update_animations.contains(&animation_id)
            && playing_group(&mut sim, group_id).is_some()
    };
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
    {
        let mut sim = borrow_state_mut(state)?;
        if playing_group(&mut sim, group_id).is_none() {
            return Ok(());
        }
        apply_group_effects(&mut sim, group_id);
    }
    fire_script_handler_state(state, animation_id, "OnFinished", Vec::new())
}

/// VERIFIED (clean-room 257): the animations of an order call `OnPlay` when
/// the order starts, in each loop.
fn run_order_play(state: &mut LuaState, group_id: u64) -> crate::Result<()> {
    let starting: Vec<u64> = {
        let mut sim = borrow_state_mut(state)?;
        let Some(group) = playing_group(&mut sim, group_id) else {
            return Ok(());
        };
        let indices = current_order(group).map(|order| order.unfinished(group));
        let indices = indices.unwrap_or_default().into_iter();
        indices
            .map(|index| group.animations[index].object_id)
            .collect()
    };
    for animation_id in starting {
        if playing_group(&mut *borrow_state_mut(state)?, group_id).is_none() {
            break;
        }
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
fn finish_pass(sim: &mut SimState, group_id: u64, order: u32) -> Next {
    if playing_group(sim, group_id).is_none() {
        return Next::Nothing;
    }
    apply_group_effects(sim, group_id);
    let Some(group) = playing_group(sim, group_id) else {
        return Next::Nothing;
    };
    match current_order(group) {
        Some(current) if current.order == order => Next::Nothing,
        Some(_) => Next::Order,
        None if group_ends(group) => Next::Nothing,
        None => {
            start_loop(group);
            Next::Loop {
                reverse: group.reverse,
            }
        }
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
    group.elapsed = match group.reverse {
        true => group.total_duration(),
        false => 0.0,
    };
    place_animations(group);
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

fn group_frame_id(sim: &SimState, group_id: u64) -> Option<u64> {
    sim.animation_groups.get(&group_id)?.frame_id
}

/// VERIFIED (clean-room 257): the argument is the whole frame time, and a
/// paused group gets the call in each frame.
fn run_group_update(state: &mut LuaState, group_id: u64, elapsed: f64) -> crate::Result<()> {
    let frame_id = {
        let sim = borrow_state(state)?;
        sim.animation_groups
            .get(&group_id)
            .filter(|group| group.playing || group.paused)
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
    let finished = playing_group(&mut sim, group_id)
        .is_some_and(|group| current_order(group).is_none() && group_ends(group));
    if finished {
        finish_playing_group(&mut sim, group_id);
    }
    settle_group(&mut sim, group_id);
    Ok(finished)
}

fn fire_group_script(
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
