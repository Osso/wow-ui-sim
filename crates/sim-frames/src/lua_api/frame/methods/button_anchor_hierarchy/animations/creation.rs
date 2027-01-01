use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};

pub(in crate::lua_api::frame::methods::button_anchor_hierarchy) fn animation_config_noop(
    _state: &mut LuaState,
) -> LuaResult<u32> {
    Ok(0)
}

pub(in crate::lua_api::frame::methods::button_anchor_hierarchy) fn set_scale_dispatch(
    state: &mut LuaState,
) -> LuaResult<u32> {
    use crate::lua_api::methods::extract_frame_id;
    if extract_frame_id(state, stack_val(state, 1)).is_some() {
        return crate::lua_api::frame::methods::core_state::set_scale(state);
    }
    animation_config_noop(state)
}

pub fn register_animation_group(
    state: &LuaState,
    parent_id: u64,
    name: Option<&str>,
) -> LuaResult<u64> {
    use crate::lua_api::animation::AnimGroupState;
    use crate::widget::{Frame, WidgetType};
    let mut child = Frame::new(WidgetType::Frame, name.map(str::to_owned), Some(parent_id));
    child.object_type_name = Some("AnimationGroup".to_string());
    let child_id = child.id;
    let mut group = AnimGroupState::new(parent_id);
    group.name = name.map(str::to_owned);
    group.frame_id = Some(child_id);
    let mut sim = borrow_state_mut(state)?;
    let gid = sim.next_anim_group_id;
    sim.next_anim_group_id += 1;
    sim.animation_groups.insert(gid, group);
    sim.anim_frame_to_group.insert(child_id, gid);
    sim.widgets.register(child);
    sim.widgets.add_child(parent_id, child_id);
    sim.invalidate_strata_buckets();
    Ok(child_id)
}

pub fn lookup_anim_group_id(state: &mut LuaState, group_frame_id: u64) -> LuaResult<u64> {
    let sim = borrow_state(state)?;
    sim.anim_frame_to_group
        .get(&group_frame_id)
        .copied()
        .ok_or_else(|| runtime_error("CreateAnimation called on non-AnimationGroup"))
}

pub fn build_animation_child(
    state: &mut LuaState,
    group_frame_id: u64,
    name: Option<String>,
    anim_type: crate::lua_api::animation::AnimationType,
) -> LuaResult<(u64, crate::lua_api::animation::AnimState)> {
    use crate::lua_api::animation::AnimState;
    use crate::widget::{Frame, WidgetType};
    let mut child = Frame::new(WidgetType::Frame, name.clone(), Some(group_frame_id));
    child.object_type_name = Some(anim_type.as_str().to_string());
    let child_id = child.id;
    let mut anim = AnimState::new(child_id, anim_type);
    anim.name = name;

    let mut sim = borrow_state_mut(state)?;
    sim.widgets.register(child);
    Ok((child_id, anim))
}

pub fn register_animation(
    state: &mut LuaState,
    group_frame_id: u64,
    group_id: u64,
    child_id: u64,
    anim: crate::lua_api::animation::AnimState,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let group = sim
        .animation_groups
        .get_mut(&group_id)
        .ok_or_else(|| runtime_error("Animation group not found"))?;
    let idx = group.animations.len();
    group.animations.push(anim);
    sim.anim_frame_to_anim.insert(child_id, (group_id, idx));
    sim.widgets.add_child(group_frame_id, child_id);
    sim.invalidate_strata_buckets();
    Ok(())
}
