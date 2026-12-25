//! Start and resume of a group. Playback state is committed before `OnPlay`,
//! which can change the group.
use super::runtime::rewind;
use super::step::{fire_group_script, group_frame_id, start_playback};
use super::{
    cache_path_targets, playable_group, refresh_active_animation_group, refresh_target_paths,
    sync_action_bar_busy_for_group,
};
use crate::lua_api::SimState;
use crate::lua_api::animation::AnimGroupState;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// VERIFIED (clean-room 257 and 263): `Play` of a playing group does nothing.
/// The offset is the time of the step that `Play` makes.
pub(super) fn play_group(
    state: &mut LuaState,
    group_id: u64,
    reverse: bool,
    offset: f64,
) -> crate::Result<()> {
    if !can_start(&*borrow_state(state)?, group_id) {
        return Ok(());
    }
    refresh_group_target_paths(state, group_id)?;
    commit_start(&mut *borrow_state_mut(state)?, group_id, reverse);
    fire_group_script(state, group_id, "OnPlay", Vec::new())?;
    start_playback(state, group_id, offset)
}

fn can_start(sim: &SimState, group_id: u64) -> bool {
    let group = sim.animation_groups.get(&group_id);
    group.is_some_and(|group| !group.playing && !group.animations.is_empty())
}

fn refresh_group_target_paths(state: &mut LuaState, group_id: u64) -> LuaResult<()> {
    let frame_id = group_frame_id(&*borrow_state(state)?, group_id);
    match frame_id {
        Some(frame_id) => refresh_target_paths(state, frame_id),
        None => Ok(()),
    }
}

fn commit_start(sim: &mut SimState, group_id: u64, reverse: bool) {
    cache_path_targets(sim, group_id);
    if let Some(group) = playable_group(sim, group_id) {
        update_group_playback(group, reverse);
    }
    refresh_active_animation_group(sim, group_id);
    sync_action_bar_busy_for_group(sim, group_id);
}

/// VERIFIED (clean-room 257): playback begins at the first order.
/// VERIFIED (clean-room 263): a paused group goes on where it is, and the
/// direction argument has no effect on it.
fn update_group_playback(group: &mut AnimGroupState, reverse: bool) {
    if !group.paused {
        group.reverse = reverse;
        group.stop_requested = false;
        group.pending_finish = false;
        rewind(group);
    }
    group.playing = true;
    group.paused = false;
    group.done = false;
    group.starting = true;
}
