//! The step that every playing group makes in each frame.
//!
//! VERIFIED (clean-room 257): the group step stores the new progress, calls
//! `OnUpdate` of the animations of the current order and then draws their
//! effects. An order that ends gives the rest of the frame to the next one.
//! `OnUpdate` of the group follows once, before the group ends.
use super::runtime::{
    apply_group_effects, finish_playing_group, place_animations, playback_orders,
    set_animation_time, settle_group, start_group_step,
};
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimGroupState, LoopType};
use crate::lua_api::env_events::fire_script_handler_state;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::dispatch_animation_on_update;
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
        return Ok(());
    }
    let loops = run_passes(state, group_id, elapsed.clamp(0.0, LONGEST_STEP))?;
    run_group_update(state, group_id, elapsed)?;
    let finished = finish_or_settle(state, group_id)?;
    for _ in 0..loops {
        fire_group_script(state, group_id, "OnLoop")?;
    }
    if finished {
        for animation_id in animation_ids(&*borrow_state(state)?, group_id) {
            fire_script_handler_state(state, animation_id, "OnFinished", Vec::new())?;
        }
        fire_group_script(state, group_id, "OnFinished")?;
    }
    Ok(())
}

/// Play orders until the time of the frame is used. Returns the loops made.
fn run_passes(state: &mut LuaState, group_id: u64, elapsed: f64) -> crate::Result<u32> {
    let mut rest = elapsed;
    let mut loops = 0;
    loop {
        let Some(pass) = advance_current_order(&mut *borrow_state_mut(state)?, group_id, rest)
        else {
            break;
        };
        run_animation_updates(state, group_id, &pass, rest)?;
        rest -= pass.used;
        let next = finish_pass(&mut *borrow_state_mut(state)?, group_id, pass.order);
        loops += u32::from(next == Next::Loop);
        match next {
            Next::Nothing => break,
            Next::Loop | Next::Order => resolve_new_order_targets(state, group_id)?,
        }
        if rest <= SHORTEST_REST {
            break;
        }
    }
    Ok(loops)
}

/// What one order did with a part of the frame.
struct Pass {
    order: u32,
    /// The animations of the order that were not done before the pass.
    running: Vec<usize>,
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
    let running = current.unfinished(group);
    for &index in &running {
        let animation = &mut group.animations[index];
        animation.finished = match reverse {
            true => within_order <= 0.0,
            false => within_order >= animation.total_time(),
        };
        set_animation_time(animation, within_order, reverse);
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

/// VERIFIED (clean-room 257): the argument is the time that remains when the
/// order starts, also in a start delay.
fn run_animation_updates(
    state: &mut LuaState,
    group_id: u64,
    pass: &Pass,
    rest: f64,
) -> crate::Result<()> {
    let scripted = scripted_animations(&*borrow_state(state)?, group_id, &pass.running);
    for animation_id in scripted {
        if playing_group(&mut *borrow_state_mut(state)?, group_id).is_none() {
            break;
        }
        dispatch_animation_on_update(state, animation_id, rest)?;
    }
    Ok(())
}

fn scripted_animations(sim: &SimState, group_id: u64, running: &[usize]) -> Vec<u64> {
    let mut scripted: Vec<(usize, u64)> = sim
        .on_update_animations
        .iter()
        .filter_map(|&id| {
            let &(owner, index) = sim.anim_frame_to_anim.get(&id)?;
            (owner == group_id && running.contains(&index)).then_some((index, id))
        })
        .collect();
    scripted.sort_unstable();
    scripted.into_iter().map(|(_, id)| id).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Next {
    Nothing,
    Order,
    Loop,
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
            Next::Loop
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

/// VERIFIED (clean-room 257): the argument is the whole frame time.
fn run_group_update(state: &mut LuaState, group_id: u64, elapsed: f64) -> crate::Result<()> {
    let frame_id = {
        let mut sim = borrow_state_mut(state)?;
        let frame_id = playing_group(&mut sim, group_id).and_then(|group| group.frame_id);
        frame_id.filter(|id| sim.on_update_animations.contains(id))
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

fn fire_group_script(state: &mut LuaState, group_id: u64, name: &str) -> crate::Result<()> {
    let frame_id = group_frame_id(&*borrow_state(state)?, group_id);
    match frame_id {
        Some(frame_id) => fire_script_handler_state(state, frame_id, name, Vec::new()),
        None => Ok(()),
    }
}

fn animation_ids(sim: &SimState, group_id: u64) -> Vec<u64> {
    let mut ids: Vec<(usize, u64)> = sim
        .anim_frame_to_anim
        .iter()
        .filter_map(|(&id, &(owner, index))| (owner == group_id).then_some((index, id)))
        .collect();
    ids.sort_unstable();
    ids.into_iter().map(|(_, id)| id).collect()
}
