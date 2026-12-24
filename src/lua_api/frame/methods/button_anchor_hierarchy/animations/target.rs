//! The object an animation changes: `childKey`, `targetKey` and XML `target`
//! (clean-room 204 A).

use super::resolve_animation_group_id;
use crate::lua_api::SimState;
use crate::lua_api::animation::AnimationTarget;
use crate::lua_api::globals::create_frame::helpers_shared::apply_parent_sub;
use crate::lua_api::globals::template::direct::is_region;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_slot_zero_id, frame_id_from_stack, frame_ref,
    table_get,
};
use crate::lua_bridge::FromStack;
use crate::widget::key_path::walk_key_path;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Only a region is a target.
pub(in super::super) fn resolve_anim_target_id(
    sim: &SimState,
    owner_id: u64,
    target: &AnimationTarget,
) -> Option<u64> {
    match target {
        AnimationTarget::Owner => Some(owner_id),
        AnimationTarget::Object(id) => sim.widgets.get(*id).map(|_| *id),
        AnimationTarget::Key { found, .. } => found.filter(|id| is_region(sim, *id)),
    }
}

/// Walk the key paths of the group of this animation or group again.
pub(super) fn refresh_target_paths(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    let group_id = resolve_animation_group_id(&*borrow_state(state)?, frame_id);
    match group_id {
        Some(group_id) => refresh_group_targets(state, group_id),
        None => Ok(()),
    }
}

pub(super) fn refresh_group_targets(state: &mut LuaState, group_id: u64) -> LuaResult<()> {
    let paths = group_key_paths(&*borrow_state(state)?, group_id);
    for (index, owner, start, key) in paths {
        let walked = walk_field_key(state, owner, start, &key)?;
        store_found(&mut *borrow_state_mut(state)?, group_id, index, walked);
    }
    Ok(())
}

/// `(animation index, group owner, start of the walk, key)` of each key target.
fn group_key_paths(sim: &SimState, group_id: u64) -> Vec<(usize, u64, u64, String)> {
    let Some(group) = sim.animation_groups.get(&group_id) else {
        return Vec::new();
    };
    let owner = group.owner_frame_id;
    let animations = group.animations.iter().enumerate();
    animations
        .filter_map(|(index, animation)| match &animation.target {
            AnimationTarget::Key { from, key, .. } => {
                Some((index, owner, from.unwrap_or(owner), key.clone()))
            }
            _ => None,
        })
        .collect()
}

fn store_found(sim: &mut SimState, group_id: u64, index: usize, object: Option<u64>) {
    let group = sim.animation_groups.get_mut(&group_id);
    let animation = group.and_then(|group| group.animations.get_mut(index));
    if let Some(AnimationTarget::Key { found, .. }) = animation.map(|a| &mut a.target) {
        *found = object;
    }
}

/// Walk the raw Lua fields. An empty key has no target.
fn walk_field_key(
    state: &mut LuaState,
    owner: u64,
    start: u64,
    key: &str,
) -> LuaResult<Option<u64>> {
    if key.is_empty() {
        return Ok(None);
    }
    let walked = walk_key_path(start, key, |current, field| {
        let next = match field {
            Some(name) => read_object_field(state, current, name)?,
            None => borrow_state(state)?
                .widgets
                .get(current)
                .and_then(|object| object.parent_id),
        };
        Ok::<_, rilua::LuaError>(borrow_state(state)?.widgets.key_step(owner, field, next))
    })?;
    Ok(walked.map(|(last, _)| last))
}

fn read_object_field(state: &mut LuaState, id: u64, name: &str) -> LuaResult<Option<u64>> {
    let object = frame_ref(state, id)?;
    let value = table_get(state, object, name);
    accepted_object(state, value)
}

/// A table whose raw `[0]` is the identity of a live object. A copy of `[0]` passes.
fn accepted_object(state: &LuaState, value: Val) -> LuaResult<Option<u64>> {
    let Val::Table(table) = value else {
        return Ok(None);
    };
    let token = state.gc.tables.get(table).map(|table| table.get_int(0));
    if !matches!(token, Some(Val::Userdata(_))) {
        return Ok(None);
    }
    let sim = borrow_state(state)?;
    Ok(extract_frame_slot_zero_id(state, value).filter(|id| sim.widgets.get(*id).is_some()))
}

/// XML `target`: one raw global read of the name after a leading `$parent`.
pub(in crate::lua_api::frame::methods::button_anchor_hierarchy) fn set_animation_target_name(
    state: &mut LuaState,
) -> LuaResult<u32> {
    let animation_id = frame_id_from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let Some(name) = expand_target_name(&*borrow_state(state)?, animation_id, &name) else {
        return Ok(0);
    };
    let globals = Val::Table(state.global);
    let value = table_get(state, globals, &name);
    let Some(target) = accepted_object(state, value)? else {
        return Ok(0);
    };
    if is_region(&*borrow_state(state)?, target) {
        super::with_animation_state_mut(state, |animation| {
            animation.target = AnimationTarget::Object(target);
        })?;
    }
    Ok(0)
}

fn expand_target_name(sim: &SimState, animation_id: u64, name: &str) -> Option<String> {
    let (group_id, _) = sim.anim_frame_to_anim.get(&animation_id)?;
    let owner = sim.animation_groups.get(group_id)?.owner_frame_id;
    Some(apply_parent_sub(name, Some(owner), sim))
}
