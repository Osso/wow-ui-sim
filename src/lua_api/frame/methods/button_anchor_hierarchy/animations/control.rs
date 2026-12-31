//! Play, Pause, Stop, Restart and Finish of a group and of one animation.
//!
//! VERIFIED (clean-room 263) if not marked. Each script can change the group,
//! so the state is read again after each call.
use super::play::play_group;
use super::runtime::{clear_playback, remove_alpha_changes};
use super::step::{animation_of, fire_group_script, start_animation};
use super::{
    apply_group_motion_state, refresh_active_animation_group, resolve_animation_group_id,
    sync_action_bar_busy_for_group,
};
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimGroupState, AnimPhase};
use crate::lua_api::env_events::fire_script_handler_state;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// The object that a control method is called on.
#[derive(Clone, Copy)]
enum Caller {
    Group(u64),
    Animation { animation_id: u64, group_id: u64 },
}

fn caller(state: &LuaState) -> LuaResult<Option<Caller>> {
    let frame_id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    if let Some(&(group_id, _)) = sim.anim_frame_to_anim.get(&frame_id) {
        let animation_id = frame_id;
        return Ok(Some(Caller::Animation {
            animation_id,
            group_id,
        }));
    }
    Ok(resolve_animation_group_id(&sim, frame_id).map(Caller::Group))
}

/// Run a control on the object that the method is called on.
fn control(
    state: &mut LuaState,
    run: impl FnOnce(&mut LuaState, Caller) -> crate::Result<()>,
) -> LuaResult<u32> {
    if let Some(caller) = caller(state)? {
        run(state, caller).map_err(|error| runtime_error(error.to_string()))?;
    }
    Ok(0)
}

pub(crate) fn animation_group_play(state: &mut LuaState) -> LuaResult<u32> {
    let (reverse, offset) = play_arguments(state);
    play(state, reverse, offset)
}

fn play(state: &mut LuaState, reverse: bool, offset: f64) -> LuaResult<u32> {
    control(state, |state, caller| match caller {
        Caller::Group(group_id) => play_group(state, group_id, reverse, offset),
        Caller::Animation { animation_id, .. } => start_animation(state, animation_id),
    })
}

pub(crate) fn animation_group_pause(state: &mut LuaState) -> LuaResult<u32> {
    control(state, |state, caller| match caller {
        Caller::Group(group_id) => pause_group(state, group_id),
        Caller::Animation {
            animation_id,
            group_id,
        } => {
            pause_group(state, group_id)?;
            pause_animation(state, animation_id)
        }
    })
}

pub(crate) fn animation_group_stop(state: &mut LuaState) -> LuaResult<u32> {
    control(state, |state, caller| match caller {
        Caller::Group(group_id) => stop_group(state, group_id, true),
        Caller::Animation { animation_id, .. } => stop_animation(state, animation_id, true),
    })
}

pub(crate) fn animation_group_restart(state: &mut LuaState) -> LuaResult<u32> {
    let (reverse, offset) = play_arguments(state);
    control(state, |state, caller| match caller {
        Caller::Group(group_id) => {
            stop_group(state, group_id, true)?;
            play_group(state, group_id, reverse, offset)
        }
        Caller::Animation { animation_id, .. } => {
            stop_animation(state, animation_id, true)?;
            start_animation(state, animation_id)
        }
    })
}

/// Only a request: the group ends at its next loop end.
pub(crate) fn animation_group_finish(state: &mut LuaState) -> LuaResult<u32> {
    control(state, |state, caller| {
        let (Caller::Group(group_id) | Caller::Animation { group_id, .. }) = caller;
        let mut sim = borrow_state_mut(state)?;
        if let Some(group) = active_group(&mut sim, group_id) {
            group.pending_finish = true;
        }
        Ok(())
    })
}

/// Its argument is not the direction.
/// VERIFIED (clean-room 526): it is `Play` forward without an offset, or `Stop`.
pub(crate) fn animation_group_set_playing(state: &mut LuaState) -> LuaResult<u32> {
    match stack_val(state, 2) {
        Val::Bool(false) | Val::Nil => animation_group_stop(state),
        _ => play(state, false, 0.0),
    }
}

fn play_arguments(state: &LuaState) -> (bool, f64) {
    let reverse = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
    let offset = match stack_val(state, 3) {
        Val::Num(value) => value,
        _ => 0.0,
    };
    (reverse, offset)
}

fn active_group(sim: &mut SimState, group_id: u64) -> Option<&mut AnimGroupState> {
    let group = sim.animation_groups.get_mut(&group_id)?;
    group.is_active().then_some(group)
}

/// `OnPause` of the started animations of the running order, then of the group.
/// No step and no effect write.
fn pause_group(state: &mut LuaState, group_id: u64) -> crate::Result<()> {
    let Some(started) = set_paused(&mut *borrow_state_mut(state)?, group_id) else {
        return Ok(());
    };
    for animation_id in started {
        if !is_paused(&*borrow_state(state)?, group_id) {
            return Ok(());
        }
        pause_animation(state, animation_id)?;
    }
    if is_paused(&*borrow_state(state)?, group_id) {
        fire_group_script(state, group_id, "OnPause", Vec::new())?;
    }
    Ok(())
}

/// Returns the animations to pause. A pause inside a start script only sets the
/// flag, so the animations go on.
fn set_paused(sim: &mut SimState, group_id: u64) -> Option<Vec<u64>> {
    let group = active_group(sim, group_id).filter(|group| group.playing)?;
    group.playing = false;
    group.paused = true;
    let starting = group.starting;
    let started = group
        .in_running_order()
        .filter(|animation| animation.phase == AnimPhase::Started)
        .map(|animation| animation.object_id)
        .collect();
    sync_action_bar_busy_for_group(sim, group_id);
    (!starting).then_some(started)
}

fn is_paused(sim: &SimState, group_id: u64) -> bool {
    let group = sim.animation_groups.get(&group_id);
    group.is_some_and(|group| group.paused)
}

fn pause_animation(state: &mut LuaState, animation_id: u64) -> crate::Result<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let animation = animation_of(&mut sim, animation_id);
        let Some(animation) = animation.filter(|a| a.phase == AnimPhase::Started) else {
            return Ok(());
        };
        animation.phase = AnimPhase::Paused;
    }
    fire_script_handler_state(state, animation_id, "OnPause", Vec::new())
}

/// `OnStop` of every animation that started since the last reset, then the
/// effects go and the group calls its own. `requested` is false for a stop that
/// no script asked for.
fn stop_group(state: &mut LuaState, group_id: u64, requested: bool) -> crate::Result<()> {
    if !may_stop(&mut *borrow_state_mut(state)?, group_id, requested) {
        return Ok(());
    }
    let animations = animations_by_order(&*borrow_state(state)?, group_id);
    for animation_id in animations {
        if active_group(&mut *borrow_state_mut(state)?, group_id).is_none() {
            return Ok(());
        }
        stop_animation(state, animation_id, requested)?;
    }
    if !remove_playback(&mut *borrow_state_mut(state)?, group_id) {
        return Ok(());
    }
    fire_group_script(state, group_id, "OnStop", vec![Val::Bool(requested)])
}

/// A `Stop` inside a start script only leaves a request, and later calls do
/// nothing until the group ends or starts from the beginning. INFERRED: the
/// group plays on.
fn may_stop(sim: &mut SimState, group_id: u64, requested: bool) -> bool {
    let Some(group) = active_group(sim, group_id) else {
        return false;
    };
    if requested && group.starting {
        group.stop_requested = true;
    }
    !(requested && group.stop_requested)
}

fn animations_by_order(sim: &SimState, group_id: u64) -> Vec<u64> {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return Vec::new();
    };
    let mut animations: Vec<_> = group.animations.iter().collect();
    animations.sort_by_key(|animation| animation.order);
    animations.iter().map(|a| a.object_id).collect()
}

/// VERIFIED (clean-room 136): the last sampled FlipBook cell stays.
fn remove_playback(sim: &mut SimState, group_id: u64) -> bool {
    let Some(group) = active_group(sim, group_id) else {
        return false;
    };
    clear_playback(group);
    remove_alpha_changes(sim, group_id);
    refresh_active_animation_group(sim, group_id);
    apply_group_motion_state(sim, group_id);
    sync_action_bar_busy_for_group(sim, group_id);
    true
}

/// The animation reads time 0 in its own `OnStop`.
fn stop_animation(state: &mut LuaState, animation_id: u64, requested: bool) -> crate::Result<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let animation = animation_of(&mut sim, animation_id);
        let Some(animation) = animation.filter(|a| a.phase != AnimPhase::Stopped) else {
            return Ok(());
        };
        animation.reset_time();
    }
    let arguments = vec![Val::Bool(requested)];
    fire_script_handler_state(state, animation_id, "OnStop", arguments)
}

/// Stop a group that has no order left at its running index. The animation that
/// left it gets no script.
///
/// VERIFIED (clean-room 267): at the removal, before the animation joins its new
/// order.
pub(super) fn stop_past_last_order(state: &mut LuaState, group_id: u64) -> LuaResult<()> {
    let is_past = active_group(&mut *borrow_state_mut(state)?, group_id)
        .is_some_and(|group| group.is_past_last_order());
    if is_past {
        stop_without_request(state, group_id)?;
    }
    Ok(())
}

/// The internal stop: its scripts get false.
pub(super) fn stop_without_request(state: &mut LuaState, group_id: u64) -> LuaResult<()> {
    stop_group(state, group_id, false).map_err(|error| runtime_error(error.to_string()))
}
