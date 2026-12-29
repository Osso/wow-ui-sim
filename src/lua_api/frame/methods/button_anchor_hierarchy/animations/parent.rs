//! Animation ownership transfer; existing group timelines are not restarted.
use crate::lua_api::SimState;
use crate::lua_api::frame::methods::methods_helpers::format_object_method;
use crate::lua_api::methods::{borrow_state_mut, extract_frame_id};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(in crate::lua_api::frame::methods::button_anchor_hierarchy) fn reparent_animation(
    state: &mut LuaState,
    frame_id: u64,
) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let Some((old_group_id, old_index)) = sim.anim_frame_to_anim.get(&frame_id).copied() else {
        return Ok(false);
    };
    let parent_id = read_parent_id(state, &sim, frame_id)?;
    let order_value = stack_val(state, 3);
    let new_group_id = validate_destination(&sim, parent_id)?;
    let order = read_order(order_value)?;
    validate_source(&sim, old_group_id, old_index)?;
    update_animation_owner(
        &mut sim,
        frame_id,
        (old_group_id, old_index),
        new_group_id,
        order,
    );
    super::super::hierarchy::apply_parent_change(&mut sim, frame_id, Some(parent_id));
    drop(sim);
    super::control::stop_without_running_order(state, old_group_id)?;
    Ok(true)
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
        Val::Num(order) if order.is_finite() && (0.0..=u32::MAX as f64).contains(&order) => {
            Ok(Some(order as u32))
        }
        _ => Err(runtime_error(
            "animation order must be a finite number in the u32 range",
        )),
    }
}

fn update_animation_owner(
    sim: &mut SimState,
    frame_id: u64,
    source: (u64, usize),
    new_group_id: u64,
    order: Option<u32>,
) {
    let index = if source.0 == new_group_id {
        source.1
    } else {
        transfer_animation(sim, frame_id, source, new_group_id)
    };
    if let Some(order) = order {
        sim.animation_groups
            .get_mut(&new_group_id)
            .unwrap()
            .animations[index]
            .order = order;
    }
}

fn transfer_animation(
    sim: &mut SimState,
    frame_id: u64,
    source: (u64, usize),
    new_group_id: u64,
) -> usize {
    let mut animation = remove_animation(sim, source);
    animation.reset_time();
    animation.path_target = None;
    let group = sim.animation_groups.get_mut(&new_group_id).unwrap();
    let new_index = group.animations.len();
    group.animations.push(animation);
    sim.anim_frame_to_anim
        .insert(frame_id, (new_group_id, new_index));
    new_index
}

fn remove_animation(
    sim: &mut SimState,
    source: (u64, usize),
) -> crate::lua_api::animation::AnimState {
    let (group_id, index) = source;
    let animations = &mut sim.animation_groups.get_mut(&group_id).unwrap().animations;
    let last = if super::uses_verified_animation_contract() {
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
    for (mapped_group, mapped_index) in sim.anim_frame_to_anim.values_mut() {
        if *mapped_group != group_id {
            continue;
        }
        if *mapped_index == last {
            *mapped_index = index;
        } else if *mapped_index > last {
            *mapped_index -= 1;
        }
    }
    removed
}
