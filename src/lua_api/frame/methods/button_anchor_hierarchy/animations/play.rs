//! Playback state is committed before dispatching reentrant OnPlay handlers.
use super::runtime::place_animations;
use super::step::start_playback;
use super::{
    cache_path_targets, playable_group, refresh_active_animation_group, refresh_target_paths,
    resolve_animation_group_id, sync_action_bar_busy_for_group,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack, frame_ref};
use crate::lua_api::script_helpers::{
    call_void_function_state, get_scripts_for_dispatch, run_script_entry,
};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn animation_group_play(state: &mut LuaState) -> LuaResult<u32> {
    let caller_id = frame_id_from_stack(state, 1)?;
    let reverse = match stack_val(state, 2) {
        Val::Nil => None,
        value => Some(!matches!(value, Val::Bool(false))),
    };
    let offset = match stack_val(state, 3) {
        Val::Num(value) => value,
        _ => 0.0,
    };
    if !is_playing(&*borrow_state(state)?, caller_id) {
        refresh_target_paths(state, caller_id)?;
    }
    let Some(start) = start_group(state, caller_id, reverse)? else {
        return Ok(0);
    };
    if let Some(frame_id) = start.frame_id {
        run_group_on_play(state, frame_id)?;
    }
    start_playback(state, start.group_id, offset, start.resumed)
        .map_err(|error| rilua::runtime_error(error.to_string()))?;
    Ok(0)
}

fn run_group_on_play(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    let frame = frame_ref(state, frame_id)?;
    for handler in get_scripts_for_dispatch(state, frame_id, "OnPlay") {
        run_script_entry(state, &handler, &[frame], call_void_function_state)
            .map_err(rilua::runtime_error)?;
    }
    Ok(())
}

/// A `Play` on a playing group does not resolve its targets again.
fn is_playing(sim: &crate::lua_api::SimState, caller_id: u64) -> bool {
    let group_id = resolve_animation_group_id(sim, caller_id);
    group_id
        .and_then(|id| sim.animation_groups.get(&id))
        .is_some_and(|group| group.playing && !group.paused)
}

/// A group that `Play` started.
struct Start {
    group_id: u64,
    frame_id: Option<u64>,
    /// Whether the group was paused.
    resumed: bool,
}

/// Returns `None` when the group plays already or has no animation.
fn start_group(
    state: &LuaState,
    caller_id: u64,
    reverse: Option<bool>,
) -> LuaResult<Option<Start>> {
    let mut sim = borrow_state_mut(state)?;
    let Some(group_id) = resolve_animation_group_id(&sim, caller_id) else {
        return Ok(None);
    };
    if !is_playing(&sim, caller_id) {
        cache_path_targets(&mut sim, group_id);
    }
    let Some(group) = playable_group(&mut sim, group_id) else {
        return Ok(None);
    };
    let start = (!group.playing).then_some(Start {
        group_id,
        frame_id: group.frame_id,
        resumed: group.paused,
    });
    update_group_playback(group, reverse);
    refresh_active_animation_group(&mut sim, group_id);
    super::apply_group_motion_state(&mut sim, group_id);
    sync_action_bar_busy_for_group(&mut sim, group_id);
    Ok(start)
}

/// VERIFIED (clean-room 257): playback begins at the first order. The offset
/// is the time of the step that `Play` makes.
fn update_group_playback(
    group: &mut crate::lua_api::animation::AnimGroupState,
    requested_reverse: Option<bool>,
) {
    let starts_new = !group.playing && !group.paused;
    let reverse = requested_reverse.unwrap_or(group.paused && group.reverse);
    let turns = group.reverse != reverse;
    group.reverse = reverse;
    if starts_new {
        group.elapsed = match reverse {
            true => group.total_duration().max(0.0),
            false => 0.0,
        };
    }
    if starts_new || turns {
        // VERIFIED (clean-room 136): reverse play starts with every animation at
        // progress 1.
        place_animations(group);
    }
    group.playing = true;
    group.paused = false;
    group.done = false;
    group.pending_finish = false;
}
