//! Animation group and animation creation/control methods.

use crate::lua_api::animation::{AnimationTarget, AnimationType};
use crate::lua_api::globals::template::direct::starts_with_parent_key;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_id, extract_frame_slot_zero_id,
    frame_id_from_stack, frame_ref, table_get,
};
use crate::lua_api::script_helpers::{
    call_error_handler_state, get_scripts_for_dispatch, protected_lua_pcall_state, run_script_entry,
};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

mod creation;
mod fields;
mod line_runtime;
mod ownership;
mod parent;
mod path;
mod path_runtime;
mod play;
mod runtime;
mod step;
mod templates;
mod transforms;
mod vertex_color;

pub(super) use ownership::resolve_animation_group_id;
pub(super) use parent::reparent_animation;
pub(super) use play::animation_group_play;

pub(super) use creation::{
    animation_config_noop, create_animation, create_animation_group, set_scale_dispatch,
};
pub(super) use fields::{
    animation_get_duration, animation_get_flipbook_columns, animation_get_flipbook_frame_height,
    animation_get_flipbook_frame_width, animation_get_flipbook_frames, animation_get_flipbook_rows,
    animation_set_duration, animation_set_end_delay, animation_set_flipbook_columns,
    animation_set_flipbook_frame_height, animation_set_flipbook_frame_width,
    animation_set_flipbook_frames, animation_set_flipbook_rows, animation_set_order,
    animation_set_start_delay, set_animation_child_key, set_animation_target_key,
};
pub(crate) use step::{advance_animation_groups, advance_animation_groups_state};

pub(crate) use path::CONTROL_POINT_METHODS;

use fields::{push_anim_field, with_animation_state_mut};
use path_runtime::apply_group_motion_state;
use runtime::{apply_group_flipbook_state, sync_action_bar_busy_for_group};
use vertex_color::apply_group_vertex_color_state;

/// The methods that only this animation type has.
pub(crate) fn own_animation_methods(
    anim_type: AnimationType,
) -> &'static [(&'static str, rilua::RustFn)] {
    match anim_type {
        AnimationType::Path => path::PATH_METHODS,
        AnimationType::VertexColor => vertex_color::VERTEX_COLOR_METHODS,
        _ => transforms::transform_methods(anim_type),
    }
}

// ── Resolve helpers ───────────────────────────────────────────────────────────

/// VERIFIED (clean-room 258): the frame step finds a group through the targets
/// of its animations, so a group with no target stays as `Play` left it.
fn refresh_active_animation_group(sim: &mut crate::lua_api::SimState, group_id: u64) {
    let active = sim.animation_groups.get(&group_id).is_some_and(|group| {
        (group.playing || group.paused || group.pending_finish) && has_target(sim, group)
    });
    if active {
        sim.active_animation_groups.insert(group_id);
    } else {
        sim.active_animation_groups.remove(&group_id);
    }
}

fn has_target(
    sim: &crate::lua_api::SimState,
    group: &crate::lua_api::animation::AnimGroupState,
) -> bool {
    let mut animations = group.animations.iter();
    animations.any(|animation| sampled_target_id(sim, group.owner_frame_id, animation).is_some())
}

/// VERIFIED (clean-room 258): `Play` of a group with no animation does nothing.
/// INFERRED: `Restart` and `Finish` too.
fn playable_group(
    sim: &mut crate::lua_api::SimState,
    group_id: u64,
) -> Option<&mut crate::lua_api::animation::AnimGroupState> {
    let group = sim.animation_groups.get_mut(&group_id)?;
    (!group.animations.is_empty()).then_some(group)
}

pub(super) fn resolve_anim_target_id(
    sim: &crate::lua_api::SimState,
    owner_id: u64,
    target: &AnimationTarget,
) -> Option<u64> {
    match target {
        AnimationTarget::Owner => Some(owner_id),
        AnimationTarget::Object(id) => sim.widgets.get(*id).map(|_| *id),
        AnimationTarget::ChildKey(key) if key.is_empty() => None,
        AnimationTarget::ChildKey(key) => last_region_on_path(sim, owner_id, key),
        AnimationTarget::TargetKey { animation_id, key } => {
            last_region_on_path(sim, *animation_id, key)
        }
    }
}

/// `Some` when a key path keeps the region of its last resolve.
fn kept_path_target(animation: &crate::lua_api::animation::AnimState) -> Option<Option<u64>> {
    animation.path_target.filter(|_| {
        matches!(
            animation.target,
            AnimationTarget::ChildKey(_) | AnimationTarget::TargetKey { .. }
        )
    })
}

/// The region that playback changes.
pub(super) fn sampled_target_id(
    sim: &crate::lua_api::SimState,
    owner_id: u64,
    animation: &crate::lua_api::animation::AnimState,
) -> Option<u64> {
    match kept_path_target(animation) {
        Some(kept) => kept.filter(|&id| sim.widgets.get(id).is_some()),
        None => resolve_anim_target_id(sim, owner_id, &animation.target),
    }
}

/// Keep the regions of the key paths of a group for its playback.
fn cache_path_targets(sim: &mut crate::lua_api::SimState, group_id: u64) {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return;
    };
    let targets: Vec<Option<u64>> = group
        .animations
        .iter()
        .map(|animation| resolve_anim_target_id(sim, group.owner_frame_id, &animation.target))
        .collect();
    if let Some(group) = sim.animation_groups.get_mut(&group_id) {
        for (animation, target) in group.animations.iter_mut().zip(targets) {
            animation.path_target = Some(target);
        }
    }
}

/// Walk a dotted key: `$parent` is the parent, any other segment a field. A missing field
/// stops at the last object, a missing parent gives no target. Only a region is a target.
fn last_region_on_path(sim: &crate::lua_api::SimState, start: u64, key: &str) -> Option<u64> {
    let mut current = start;
    for segment in key.split('.') {
        let object = sim.widgets.get(current)?;
        if starts_with_parent_key(segment) {
            current = object.parent_id?;
        } else if let Some(child_id) = object.children_keys.get(segment) {
            current = *child_id;
        } else {
            break;
        }
    }
    is_animation_target(sim, current).then_some(current)
}

/// Read the key paths of a group again from the Lua fields. A second assignment to a field does
/// not call `__newindex`, so `children_keys` can still hold the first object.
fn refresh_target_paths(state: &mut LuaState, animation_or_group_id: u64) -> LuaResult<()> {
    let paths = group_target_paths(&*borrow_state(state)?, animation_or_group_id);
    for (start, key) in paths {
        refresh_path_fields(state, start, &key)?;
    }
    Ok(())
}

fn group_target_paths(sim: &crate::lua_api::SimState, id: u64) -> Vec<(u64, String)> {
    let group = resolve_animation_group_id(sim, id).and_then(|id| sim.animation_groups.get(&id));
    let Some(group) = group else {
        return Vec::new();
    };
    let path = |target: &AnimationTarget| match target {
        AnimationTarget::ChildKey(key) => Some((group.owner_frame_id, key.clone())),
        AnimationTarget::TargetKey { animation_id, key } => Some((*animation_id, key.clone())),
        AnimationTarget::Owner | AnimationTarget::Object(_) => None,
    };
    group
        .animations
        .iter()
        .filter_map(|a| path(&a.target))
        .collect()
}

fn refresh_path_fields(state: &mut LuaState, start: u64, key: &str) -> LuaResult<()> {
    let mut current = start;
    for segment in key.split('.') {
        let next = if starts_with_parent_key(segment) {
            let sim = borrow_state(state)?;
            sim.widgets.get(current).and_then(|object| object.parent_id)
        } else {
            refresh_child_key(state, current, segment)?
        };
        let Some(next) = next else { break };
        current = next;
    }
    Ok(())
}

/// The frame in a field. A field that holds no frame any more drops its key.
fn refresh_child_key(state: &mut LuaState, parent_id: u64, key: &str) -> LuaResult<Option<u64>> {
    let parent = frame_ref(state, parent_id)?;
    let field = table_get(state, parent, key);
    let child_id = extract_frame_id(state, field);
    if let Some(parent) = borrow_state_mut(state)?.widgets.get_mut(parent_id) {
        match child_id {
            Some(child_id) => parent.children_keys.insert(key.to_string(), child_id),
            None => parent.children_keys.remove(key),
        };
    }
    Ok(child_id)
}

// ── Animation group queries ───────────────────────────────────────────────────

pub(super) fn get_animation_groups(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut groups: Vec<(u64, u64)> = {
        let sim = borrow_state(state)?;
        sim.anim_frame_to_group
            .iter()
            .filter(|&(_, &gid)| {
                sim.animation_groups
                    .get(&gid)
                    .is_some_and(|g| g.owner_frame_id == id)
            })
            .map(|(&fid, &gid)| (gid, fid))
            .collect()
    };
    groups.sort_unstable_by_key(|&(gid, _)| gid);
    let count = groups.len() as u32;
    for (_, fid) in groups {
        let val = frame_ref(state, fid)?;
        state.push(val);
    }
    Ok(count)
}

pub(super) fn get_animations(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let mut animation_frame_ids: Vec<(usize, u64)> = {
        let sim = borrow_state(state)?;
        let Some(group_id) = sim.anim_frame_to_group.get(&group_frame_id).copied() else {
            return Ok(0);
        };
        sim.anim_frame_to_anim
            .iter()
            .filter_map(|(&frame_id, &(mapped_group_id, animation_index))| {
                (mapped_group_id == group_id).then_some((animation_index, frame_id))
            })
            .collect()
    };
    animation_frame_ids.sort_unstable_by_key(|(animation_index, _)| *animation_index);
    let count = animation_frame_ids.len() as u32;
    for (_, frame_id) in animation_frame_ids {
        let animation_ref = frame_ref(state, frame_id)?;
        state.push(animation_ref);
    }
    Ok(count)
}

pub(super) fn get_animation_target(state: &mut LuaState) -> LuaResult<u32> {
    let animation_frame_id = frame_id_from_stack(state, 1)?;
    refresh_target_paths(state, animation_frame_id)?;
    let target_id = animation_target_for_frame(&*borrow_state(state)?, animation_frame_id);
    match target_id {
        Some(id) => {
            let target = frame_ref(state, id)?;
            state.push(target);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn animation_target_for_frame(sim: &crate::lua_api::SimState, id: u64) -> Option<u64> {
    let (group_id, index) = sim.anim_frame_to_anim.get(&id)?;
    let group = sim.animation_groups.get(group_id)?;
    let animation = group.animations.get(*index)?;
    resolve_anim_target_id(sim, group.owner_frame_id, &animation.target)
}

pub(super) fn set_animation_target(state: &mut LuaState) -> LuaResult<u32> {
    if !uses_verified_animation_contract() {
        return animation_config_noop(state);
    }
    let target = read_animation_target(state)?;
    with_animation_state_mut(state, |animation| {
        animation.target = AnimationTarget::Object(target)
    })?;
    state.push(Val::Bool(true));
    Ok(1)
}

fn uses_verified_animation_contract() -> bool {
    use crate::client_profile::ACTIVE;
    ACTIVE.shares_retail_12_api()
}

fn read_animation_target(state: &LuaState) -> LuaResult<u64> {
    let value = stack_val(state, 2);
    let reason = match value {
        Val::Nil => "",
        Val::Table(_) => {
            if let Some(id) = extract_frame_slot_zero_id(state, value)
                && is_animation_target(&*borrow_state(state)?, id)
            {
                return Ok(id);
            }
            "Wrong object type for function - "
        }
        _ => "Attempt to find 'this' in non-table object (used '.' instead of ':' ?) - ",
    };
    Err(rilua::runtime_error(format!(
        "bad argument #1 to 'SetTarget' ({reason}Usage: local success = self:SetTarget(target))"
    )))
}

fn is_animation_target(sim: &crate::lua_api::SimState, id: u64) -> bool {
    sim.widgets.get(id).is_some_and(|frame| {
        !sim.anim_frame_to_anim.contains_key(&id)
            && !sim.anim_frame_to_group.contains_key(&id)
            && frame.object_type_name.as_deref() != Some("ControlPoint")
    })
}

pub(super) fn get_region_parent(state: &mut LuaState) -> LuaResult<u32> {
    let animation_frame_id = frame_id_from_stack(state, 1)?;
    let owner_id = {
        let sim = borrow_state(state)?;
        let Some((group_id, _)) = sim.anim_frame_to_anim.get(&animation_frame_id) else {
            return Ok(0);
        };
        sim.animation_groups
            .get(group_id)
            .map(|group| group.owner_frame_id)
    };
    let Some(owner_id) = owner_id else {
        return Ok(0);
    };
    let owner_ref = frame_ref(state, owner_id)?;
    state.push(owner_ref);
    Ok(1)
}

// ── Animation group control ───────────────────────────────────────────────────

pub(super) fn animation_group_pause(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(group_id) = resolve_animation_group_id(&sim, group_frame_id) {
        if let Some(group) = sim.animation_groups.get_mut(&group_id)
            && group.playing
        {
            group.playing = false;
            group.paused = true;
        }
        refresh_active_animation_group(&mut sim, group_id);
        sync_action_bar_busy_for_group(&mut sim, group_id);
    }
    Ok(0)
}

pub(super) fn animation_group_stop(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let notification = {
        let mut sim = borrow_state_mut(state)?;
        let Some(group_id) = resolve_animation_group_id(&sim, group_frame_id) else {
            return Ok(0);
        };
        let notification = if let Some(group) = sim.animation_groups.get_mut(&group_id) {
            let notification = group.playing.then_some(group.frame_id).flatten();
            runtime::stop_group(group);
            notification
        } else {
            None
        };
        refresh_active_animation_group(&mut sim, group_id);
        // VERIFIED (clean-room 136): the last sampled FlipBook cell stays.
        apply_group_motion_state(&mut sim, group_id);
        sync_action_bar_busy_for_group(&mut sim, group_id);
        notification
    };
    if let Some(frame_id) = notification {
        fire_group_stop_handlers(state, frame_id)?;
    }
    Ok(0)
}

fn fire_group_stop_handlers(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    let frame = frame_ref(state, frame_id)?;
    for handler in get_scripts_for_dispatch(state, frame_id, "OnStop") {
        if let Err(error) = run_script_entry(state, &handler, &[frame], protected_lua_pcall_state) {
            call_error_handler_state(state, &error);
        }
    }
    Ok(())
}

pub(super) fn animation_group_is_playing(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let playing = {
        let sim = borrow_state(state)?;
        resolve_animation_group_id(&sim, group_frame_id)
            .and_then(|group_id| {
                sim.animation_groups
                    .get(&group_id)
                    .map(|group| group.playing)
            })
            .unwrap_or(false)
    };
    state.push(Val::Bool(playing));
    Ok(1)
}

pub(super) fn animation_group_is_paused(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let paused = {
        let sim = borrow_state(state)?;
        resolve_animation_group_id(&sim, group_frame_id)
            .and_then(|group_id| {
                sim.animation_groups
                    .get(&group_id)
                    .map(|group| group.paused)
            })
            .unwrap_or(false)
    };
    state.push(Val::Bool(paused));
    Ok(1)
}

pub(super) fn animation_group_set_playing(state: &mut LuaState) -> LuaResult<u32> {
    let playing = match stack_val(state, 2) {
        Val::Bool(value) => value,
        Val::Nil => false,
        _ => true,
    };
    if playing {
        animation_group_play(state)
    } else {
        animation_group_stop(state)
    }
}

pub(super) fn animation_group_restart(state: &mut LuaState) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    refresh_target_paths(state, frame_id)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(group_id) = resolve_animation_group_id(&sim, frame_id) {
        if let Some(group) = playable_group(&mut sim, group_id) {
            group.playing = true;
            group.paused = false;
            group.done = false;
            group.pending_finish = false;
            group.elapsed = 0.0;
            runtime::place_animations(group);
        }
        cache_path_targets(&mut sim, group_id);
        refresh_active_animation_group(&mut sim, group_id);
        apply_group_flipbook_state(&mut sim, group_id);
        apply_group_vertex_color_state(&mut sim, group_id);
        apply_group_motion_state(&mut sim, group_id);
    }
    Ok(0)
}

pub(super) fn animation_group_finish(state: &mut LuaState) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(group_id) = resolve_animation_group_id(&sim, frame_id) {
        if let Some(group) = playable_group(&mut sim, group_id) {
            group.playing = true;
            group.paused = false;
            group.pending_finish = true;
        }
        refresh_active_animation_group(&mut sim, group_id);
    }
    Ok(0)
}

pub(super) fn animation_group_is_done(state: &mut LuaState) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    let done = {
        let sim = borrow_state(state)?;
        resolve_animation_group_id(&sim, frame_id)
            .and_then(|group_id| sim.animation_groups.get(&group_id).map(|group| group.done))
            .unwrap_or(false)
    };
    state.push(Val::Bool(done));
    Ok(1)
}

pub(super) fn animation_group_get_duration(state: &mut LuaState) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    let duration = {
        let sim = borrow_state(state)?;
        resolve_animation_group_id(&sim, frame_id)
            .and_then(|group_id| sim.animation_groups.get(&group_id))
            .map(animation_group_total_duration)
            .unwrap_or(0.0)
    };
    state.push(Val::Num(duration));
    Ok(1)
}

pub(super) fn animation_group_set_looping(state: &mut LuaState) -> LuaResult<u32> {
    use super::shared::opt_string;
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let looping = opt_string(state, 2).unwrap_or_default();
    let mut sim = borrow_state_mut(state)?;
    if let Some(group_id) = sim.anim_frame_to_group.get(&group_frame_id).copied()
        && let Some(group) = sim.animation_groups.get_mut(&group_id)
    {
        group.looping = crate::lua_api::animation::LoopType::from_str(&looping);
    }
    Ok(0)
}

pub(super) fn animation_group_get_looping(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let looping = {
        let sim = borrow_state(state)?;
        resolve_animation_group_id(&sim, group_frame_id)
            .and_then(|group_id| sim.animation_groups.get(&group_id))
            .map(group_loop_name)
            .unwrap_or("NONE")
    };
    let value = crate::lua_api::methods::create_string_static(state, looping);
    state.push(value);
    Ok(1)
}

pub(super) fn animation_group_get_loop_state(state: &mut LuaState) -> LuaResult<u32> {
    animation_group_get_looping(state)
}

pub(super) fn animation_group_set_animation_speed_multiplier(
    state: &mut LuaState,
) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let speed = match stack_val(state, 2) {
        Val::Num(value) if value.is_finite() => value,
        _ => 1.0,
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(group_id) = sim.anim_frame_to_group.get(&group_frame_id).copied()
        && let Some(group) = sim.animation_groups.get_mut(&group_id)
    {
        group.speed_multiplier = speed.max(0.0);
    }
    Ok(0)
}

pub(super) fn animation_group_get_animation_speed_multiplier(
    state: &mut LuaState,
) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let speed = {
        let sim = borrow_state(state)?;
        resolve_animation_group_id(&sim, group_frame_id)
            .and_then(|group_id| sim.animation_groups.get(&group_id))
            .map(|group| group.speed_multiplier)
            .unwrap_or(1.0)
    };
    state.push(Val::Num(speed));
    Ok(1)
}

pub(super) fn animation_group_set_to_final_alpha(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let set_to_final_alpha = matches!(stack_val(state, 2), Val::Bool(true));
    let mut sim = borrow_state_mut(state)?;
    if let Some(group_id) = sim.anim_frame_to_group.get(&group_frame_id).copied()
        && let Some(group) = sim.animation_groups.get_mut(&group_id)
    {
        group.set_to_final_alpha = set_to_final_alpha;
    }
    Ok(0)
}

pub(super) fn animation_group_is_set_to_final_alpha(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let value = {
        let sim = borrow_state(state)?;
        resolve_animation_group_id(&sim, group_frame_id)
            .and_then(|group_id| sim.animation_groups.get(&group_id))
            .is_some_and(|group| group.set_to_final_alpha)
    };
    push_group_bool(state, value)
}

pub(super) fn animation_group_get_to_final_alpha(state: &mut LuaState) -> LuaResult<u32> {
    animation_group_is_set_to_final_alpha(state)
}

pub(super) fn animation_group_is_pending_finish(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let value = {
        let sim = borrow_state(state)?;
        resolve_animation_group_id(&sim, group_frame_id)
            .and_then(|group_id| sim.animation_groups.get(&group_id))
            .is_some_and(|group| group.pending_finish)
    };
    push_group_bool(state, value)
}

pub(super) fn animation_group_is_reverse(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let value = {
        let sim = borrow_state(state)?;
        resolve_animation_group_id(&sim, group_frame_id)
            .and_then(|group_id| sim.animation_groups.get(&group_id))
            .is_some_and(|group| group.reverse)
    };
    push_group_bool(state, value)
}

pub(super) fn animation_group_get_elapsed(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let value = {
        let sim = borrow_state(state)?;
        resolve_animation_group_id(&sim, group_frame_id)
            .and_then(|group_id| sim.animation_groups.get(&group_id))
            .map(|group| group.elapsed)
            .unwrap_or(0.0)
    };
    push_group_num(state, value)
}

pub(super) fn animation_group_get_progress(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let value = {
        let sim = borrow_state(state)?;
        resolve_animation_group_id(&sim, group_frame_id)
            .and_then(|group_id| sim.animation_groups.get(&group_id))
            .map(group_elapsed_progress)
            .unwrap_or(0.0)
    };
    push_group_num(state, value)
}

pub(super) fn animation_group_get_smooth_progress(state: &mut LuaState) -> LuaResult<u32> {
    animation_group_get_progress(state)
}

pub(super) fn animation_group_remove_animations(state: &mut LuaState) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(group_id) = sim.anim_frame_to_group.get(&group_frame_id).copied() else {
        return Ok(0);
    };
    let removed: Vec<u64> = sim
        .anim_frame_to_anim
        .iter()
        .filter_map(|(&frame_id, &(mapped_group_id, _))| {
            (mapped_group_id == group_id).then_some(frame_id)
        })
        .collect();
    sim.anim_frame_to_anim
        .retain(|_, (mapped_group_id, _)| *mapped_group_id != group_id);
    if let Some(group) = sim.animation_groups.get_mut(&group_id) {
        group.animations.clear();
        group.elapsed = 0.0;
        group.pending_finish = false;
        group.done = false;
    }
    for frame_id in removed {
        if let Some(frame) = sim.widgets.get_mut(frame_id) {
            frame.parent_id = Some(group_frame_id);
        }
    }
    Ok(0)
}

// ── Animation state accessors ─────────────────────────────────────────────────

pub(super) fn animation_set_smoothing(state: &mut LuaState) -> LuaResult<u32> {
    let smoothing = super::shared::opt_string(state, 2).unwrap_or_else(|| "NONE".to_string());
    with_animation_state_mut(state, |a| a.smoothing = smoothing.clone())?;
    Ok(0)
}

pub(super) fn animation_get_smoothing(state: &mut LuaState) -> LuaResult<u32> {
    let value = {
        let animation_frame_id = frame_id_from_stack(state, 1)?;
        let sim = borrow_state(state)?;
        sim.anim_frame_to_anim
            .get(&animation_frame_id)
            .and_then(|(group_id, animation_index)| {
                sim.animation_groups
                    .get(group_id)
                    .and_then(|group| group.animations.get(*animation_index))
            })
            .map(|animation| animation_smoothing_name(animation).to_string())
            .unwrap_or_else(|| "NONE".to_string())
    };
    let value = crate::lua_api::methods::create_string(state, &value);
    state.push(value);
    Ok(1)
}

pub(super) fn animation_set_from_alpha(state: &mut LuaState) -> LuaResult<u32> {
    let value = match stack_val(state, 2) {
        Val::Num(n) => n,
        _ => 0.0,
    };
    with_animation_state_mut(state, |a| a.from_alpha = value)?;
    Ok(0)
}

pub(super) fn animation_get_from_alpha(state: &mut LuaState) -> LuaResult<u32> {
    push_anim_field(state, |a| a.from_alpha)
}

pub(super) fn animation_set_to_alpha(state: &mut LuaState) -> LuaResult<u32> {
    let value = match stack_val(state, 2) {
        Val::Num(n) => n,
        _ => 1.0,
    };
    with_animation_state_mut(state, |a| a.to_alpha = value)?;
    Ok(0)
}

pub(super) fn animation_get_to_alpha(state: &mut LuaState) -> LuaResult<u32> {
    push_anim_field(state, |a| a.to_alpha)
}

#[cfg(feature = "retail-12-1-0")]
pub(super) fn animation_set_from_percent(state: &mut LuaState) -> LuaResult<u32> {
    let value = <f64 as crate::lua_bridge::FromStack>::from_stack(state, 2)?;
    with_animation_state_mut(state, |a| a.from_percent = value)?;
    Ok(0)
}

#[cfg(feature = "retail-12-1-0")]
pub(super) fn animation_get_from_percent(state: &mut LuaState) -> LuaResult<u32> {
    push_anim_field(state, |a| a.from_percent)
}

#[cfg(feature = "retail-12-1-0")]
pub(super) fn animation_set_to_percent(state: &mut LuaState) -> LuaResult<u32> {
    let value = <f64 as crate::lua_bridge::FromStack>::from_stack(state, 2)?;
    with_animation_state_mut(state, |a| a.to_percent = value)?;
    Ok(0)
}

#[cfg(feature = "retail-12-1-0")]
pub(super) fn animation_get_to_percent(state: &mut LuaState) -> LuaResult<u32> {
    push_anim_field(state, |a| a.to_percent)
}

pub(super) fn animation_set_change(state: &mut LuaState) -> LuaResult<u32> {
    let change = match stack_val(state, 2) {
        Val::Num(n) => n,
        _ => 0.0,
    };
    with_animation_state_mut(state, |a| a.to_alpha = a.from_alpha + change)?;
    Ok(0)
}

pub(super) fn animation_get_order(state: &mut LuaState) -> LuaResult<u32> {
    push_anim_field(state, |a| a.order as f64)
}

pub(super) fn animation_get_start_delay(state: &mut LuaState) -> LuaResult<u32> {
    push_anim_field(state, |a| a.start_delay)
}

pub(super) fn animation_get_end_delay(state: &mut LuaState) -> LuaResult<u32> {
    push_anim_field(state, |a| a.end_delay)
}

pub(super) fn animation_get_elapsed(state: &mut LuaState) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    let value = {
        let sim = borrow_state(state)?;
        if let Some(group_id) = sim.anim_frame_to_group.get(&frame_id).copied() {
            sim.animation_groups
                .get(&group_id)
                .map(|group| group.elapsed)
                .unwrap_or(0.0)
        } else {
            sim.anim_frame_to_anim
                .get(&frame_id)
                .and_then(|(group_id, animation_index)| {
                    sim.animation_groups
                        .get(group_id)
                        .and_then(|group| group.animations.get(*animation_index))
                        .map(|animation| animation.elapsed)
                })
                .unwrap_or(0.0)
        }
    };
    push_group_num(state, value)
}

pub(super) fn animation_get_progress(state: &mut LuaState) -> LuaResult<u32> {
    push_stored_progress(state, |animation| animation.progress)
}

pub(super) fn animation_get_smooth_progress(state: &mut LuaState) -> LuaResult<u32> {
    push_stored_progress(state, |animation| animation.smooth_progress)
}

fn push_stored_progress(
    state: &mut LuaState,
    select: impl FnOnce(&crate::lua_api::animation::AnimState) -> f64,
) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    let value = progress_for_frame(&*borrow_state(state)?, frame_id, select).unwrap_or(0.0);
    push_group_num(state, value)
}

pub(super) fn animation_is_stopped(state: &mut LuaState) -> LuaResult<u32> {
    let animation_frame_id = frame_id_from_stack(state, 1)?;
    let value = {
        let sim = borrow_state(state)?;
        sim.anim_frame_to_anim
            .get(&animation_frame_id)
            .and_then(|(group_id, _)| sim.animation_groups.get(group_id))
            .is_none_or(|group| !group.playing)
    };
    push_group_bool(state, value)
}

pub(super) fn animation_is_delaying(state: &mut LuaState) -> LuaResult<u32> {
    let animation_frame_id = frame_id_from_stack(state, 1)?;
    let value = {
        let sim = borrow_state(state)?;
        sim.anim_frame_to_anim
            .get(&animation_frame_id)
            .and_then(|(group_id, animation_index)| {
                sim.animation_groups.get(group_id).and_then(|group| {
                    group
                        .animations
                        .get(*animation_index)
                        .map(|animation| animation_is_in_start_delay(group, animation))
                })
            })
            .unwrap_or(false)
    };
    push_group_bool(state, value)
}

fn animation_is_in_start_delay(
    group: &crate::lua_api::animation::AnimGroupState,
    animation: &crate::lua_api::animation::AnimState,
) -> bool {
    let mut preceding_orders = std::collections::BTreeMap::<u32, f64>::new();
    for prior in &group.animations {
        if prior.order >= animation.order {
            continue;
        }
        let duration = prior.total_time().max(0.0);
        preceding_orders
            .entry(prior.order)
            .and_modify(|longest| *longest = longest.max(duration))
            .or_insert(duration);
    }
    let order_start: f64 = preceding_orders.into_values().sum();
    let within_order = group.elapsed - order_start;
    // Active elapsed has already had this delay removed by the tick processor.
    within_order >= 0.0 && within_order < animation.start_delay.max(0.0)
}

pub(super) fn animation_group_total_duration(
    group: &crate::lua_api::animation::AnimGroupState,
) -> f64 {
    group.total_duration()
}

fn push_group_bool(state: &mut LuaState, value: bool) -> LuaResult<u32> {
    state.push(Val::Bool(value));
    Ok(1)
}

pub(super) fn push_group_num(state: &mut LuaState, value: f64) -> LuaResult<u32> {
    state.push(Val::Num(value));
    Ok(1)
}

pub(super) fn current_group_total_duration(
    group: &crate::lua_api::animation::AnimGroupState,
) -> f64 {
    animation_group_total_duration(group)
}

fn group_elapsed_progress(group: &crate::lua_api::animation::AnimGroupState) -> f64 {
    let duration = current_group_total_duration(group);
    if duration <= 0.0 {
        0.0
    } else {
        (group.elapsed / duration).clamp(0.0, 1.0)
    }
}

/// The progress of a group, or the selected progress of an animation.
fn progress_for_frame(
    sim: &crate::lua_api::SimState,
    frame_id: u64,
    select: impl FnOnce(&crate::lua_api::animation::AnimState) -> f64,
) -> Option<f64> {
    if let Some(group_id) = sim.anim_frame_to_group.get(&frame_id) {
        return sim
            .animation_groups
            .get(group_id)
            .map(group_elapsed_progress);
    }
    let (group_id, index) = sim.anim_frame_to_anim.get(&frame_id)?;
    let group = sim.animation_groups.get(group_id)?;
    group.animations.get(*index).map(select)
}

fn animation_smoothing_name(animation: &crate::lua_api::animation::AnimState) -> &str {
    animation.smoothing.as_str()
}

fn group_loop_name(group: &crate::lua_api::animation::AnimGroupState) -> &'static str {
    match group.looping {
        crate::lua_api::animation::LoopType::None => "NONE",
        crate::lua_api::animation::LoopType::Repeat => "REPEAT",
        crate::lua_api::animation::LoopType::Bounce => "BOUNCE",
    }
}
