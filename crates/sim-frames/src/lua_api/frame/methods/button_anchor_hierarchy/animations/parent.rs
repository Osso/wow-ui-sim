//! Animation ownership transfer; existing group timelines are not restarted.
use super::step::animation_of;
use crate::lua_api::SimState;
use crate::lua_api::animation::{AnimGroupState, AnimState};
use crate::lua_api::frame::methods::methods_helpers::format_object_method;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_id, frame_id_from_stack,
};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(in crate::lua_api::frame::methods::button_anchor_hierarchy) fn reparent_animation(
    state: &mut LuaState,
    frame_id: u64,
) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let Some((old_group_id, old_index)) = sim.anim_frame_to_anim.get(&frame_id).copied() else {
        return Ok(false);
    };
    let parent_id = read_parent_id(state, &sim, frame_id)?;
    let new_group_id = validate_destination(&sim, parent_id)?;
    let order = read_order(stack_val(state, 3))?;
    validate_source(&sim, old_group_id, old_index)?;
    drop(sim);
    move_animation(state, frame_id, new_group_id, order)?;
    let mut sim = borrow_state_mut(state)?;
    super::super::hierarchy::apply_parent_change(&mut sim, frame_id, Some(parent_id));
    Ok(true)
}

/// `SetOrder` is `SetParent` in the same group (VERIFIED, clean-room 267).
pub(in crate::lua_api::frame::methods::button_anchor_hierarchy) fn animation_set_order(
    state: &mut LuaState,
) -> LuaResult<u32> {
    let animation_id = frame_id_from_stack(state, 1)?;
    let order = match stack_val(state, 2) {
        Val::Num(value) => limited_order(value),
        _ => 0,
    };
    let group_id = borrow_state(state)?
        .anim_frame_to_anim
        .get(&animation_id)
        .map(|&(group_id, _)| group_id);
    if let Some(group_id) = group_id {
        move_animation(state, animation_id, group_id, Some(order))?;
    }
    Ok(0)
}

fn read_parent_id(state: &LuaState, sim: &SimState, frame_id: u64) -> LuaResult<u64> {
    let parent = stack_val(state, 2);
    if parent == Val::Nil && state.top.saturating_sub(state.base) >= 2 {
        let animation = sim.widgets.get(frame_id);
        let name = animation.and_then(|frame| frame.name.as_deref());
        let object_type = animation
            .and_then(|frame| frame.object_type_name.as_deref())
            .unwrap_or("Animation");
        let method = format_object_method(name, object_type, "SetParent");
        return Err(runtime_error(format!(
            "{method}: Cannot set a 'nil' parent"
        )));
    }
    extract_frame_id(state, parent)
        .ok_or_else(|| runtime_error("animation parent must be an AnimationGroup"))
}

fn validate_destination(sim: &SimState, parent_id: u64) -> LuaResult<u64> {
    let group_id = sim
        .anim_frame_to_group
        .get(&parent_id)
        .copied()
        .ok_or_else(|| runtime_error("animation parent must be an AnimationGroup"))?;
    if !sim.animation_groups.contains_key(&group_id) {
        return Err(runtime_error("animation destination group is missing"));
    }
    Ok(group_id)
}

fn validate_source(sim: &SimState, group_id: u64, index: usize) -> LuaResult<()> {
    let animation = sim
        .animation_groups
        .get(&group_id)
        .and_then(|group| group.animations.get(index));
    if animation.is_none() {
        return Err(runtime_error("animation source ownership is inconsistent"));
    }
    Ok(())
}

fn read_order(value: Val) -> LuaResult<Option<u32>> {
    match value {
        Val::Nil => Ok(None),
        Val::Num(order) if !order.is_nan() => Ok(Some(limited_order(order))),
        _ => Err(runtime_error("animation order must be a number")),
    }
}

/// VERIFIED (clean-room 267).
fn limited_order(order: f64) -> u32 {
    order.clamp(0.0, 99.0) as u32
}

/// Take an animation out of its order and put it at the end of another one. The
/// same order of the same group changes nothing.
///
/// VERIFIED (clean-room 267): the animation keeps its state and time and gets no
/// script. Its old group can stop, before the animation joins the new order.
fn move_animation(
    state: &mut LuaState,
    animation_id: u64,
    group_id: u64,
    order: Option<u32>,
) -> LuaResult<()> {
    let old_group_id = {
        let mut sim = borrow_state_mut(state)?;
        let old_group_id = sim.anim_frame_to_anim[&animation_id].0;
        let Some(animation) = animation_of(&mut sim, animation_id) else {
            return Ok(());
        };
        let order = order.unwrap_or(animation.order);
        if old_group_id == group_id && order == animation.order {
            return Ok(());
        }
        let mut animation = remove_animation(&mut sim, animation_id);
        animation.order = order;
        if old_group_id != group_id {
            animation.path_target = None;
        }
        detach_animations(&mut sim, vec![animation]);
        old_group_id
    };
    super::control::stop_past_last_order(state, old_group_id)?;
    let mut sim = borrow_state_mut(state)?;
    let animation = remove_animation(&mut sim, animation_id);
    sim.animation_groups
        .get_mut(&group_id)
        .unwrap()
        .animations
        .push(animation);
    index_animations(&mut sim, group_id);
    Ok(())
}

/// Keep animations that leave their group, see [`AnimGroupState::detached`].
pub(super) fn detach_animations(sim: &mut SimState, animations: Vec<AnimState>) {
    let group_id = sim.next_anim_group_id;
    sim.next_anim_group_id += 1;
    sim.animation_groups
        .insert(group_id, AnimGroupState::detached(animations));
    index_animations(sim, group_id);
}

fn index_animations(sim: &mut SimState, group_id: u64) {
    let animations = &sim.animation_groups[&group_id].animations;
    for (index, animation) in animations.iter().enumerate() {
        sim.anim_frame_to_anim
            .insert(animation.object_id, (group_id, index));
    }
}

/// The last animation of the same order takes the free place.
fn remove_animation(sim: &mut SimState, animation_id: u64) -> AnimState {
    let (group_id, index) = sim.anim_frame_to_anim[&animation_id];
    let group = sim.animation_groups.get_mut(&group_id).unwrap();
    let animations = &mut group.animations;
    let last = if crate::client_profile::ACTIVE.shares_retail_12_api() {
        let order = animations[index].order;
        animations
            .iter()
            .rposition(|animation| animation.order == order)
            .unwrap()
    } else {
        index
    };
    animations.swap(index, last);
    let removed = animations.remove(last);
    if group.is_detached() && group.animations.is_empty() {
        sim.animation_groups.remove(&group_id);
    } else {
        index_animations(sim, group_id);
    }
    removed
}
