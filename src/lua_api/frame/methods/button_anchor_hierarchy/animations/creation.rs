use crate::lua_api::animation::AnimationType;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack, frame_ref};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

use super::super::font_strings::resolve_child_name;
use super::super::shared::bind_named_child_global;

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

// ── Creation ──────────────────────────────────────────────────────────────────

/// CreateAnimationGroup([name [, inherits]]) -> animationGroup
pub(in crate::lua_api::frame::methods::button_anchor_hierarchy) fn create_animation_group(
    state: &mut LuaState,
) -> LuaResult<u32> {
    let parent_id = frame_id_from_stack(state, 1)?;
    let name_raw: Option<String> = Option::<String>::from_stack(state, 2)?;
    let inherits: Option<String> = Option::<String>::from_stack(state, 3)?;
    validate_animation_group_template(state, inherits.as_deref())?;
    let name = resolve_child_name(state, name_raw, parent_id);
    let child_id = register_animation_group_child(state, parent_id, &name)?;
    if let Some(name) = &name {
        bind_named_child_global(state, name, child_id)?;
    }
    apply_animation_group_inherits(state, child_id, inherits.as_deref())?;
    let val = frame_ref(state, child_id)?;
    state.push(val);
    Ok(1)
}

fn validate_animation_group_template(state: &mut LuaState, name: Option<&str>) -> LuaResult<()> {
    if let Some(name) = name.filter(|name| !name.trim().is_empty()) {
        crate::lua_api::globals::create_frame::validate_child_template(state, name)?;
    }
    Ok(())
}

fn register_animation_group_child(
    state: &mut LuaState,
    parent_id: u64,
    name: &Option<String>,
) -> LuaResult<u64> {
    use crate::lua_api::animation::AnimGroupState;
    use crate::widget::{Frame, WidgetType};
    let mut child = Frame::new(WidgetType::Frame, name.clone(), Some(parent_id));
    child.object_type_name = Some("AnimationGroup".to_string());
    let child_id = child.id;
    let mut sim = borrow_state_mut(state)?;
    let gid = sim.next_anim_group_id;
    sim.next_anim_group_id += 1;
    let mut group = AnimGroupState::new(parent_id);
    group.name = name.clone();
    group.frame_id = Some(child_id);
    sim.animation_groups.insert(gid, group);
    sim.anim_frame_to_group.insert(child_id, gid);
    sim.widgets.register(child);
    sim.widgets.add_child(parent_id, child_id);
    sim.invalidate_strata_buckets();
    Ok(child_id)
}

fn apply_animation_group_inherits(
    state: &mut LuaState,
    child_id: u64,
    inherits: Option<&str>,
) -> LuaResult<()> {
    let Some(inherits) = inherits.filter(|name| !name.trim().is_empty()) else {
        return Ok(());
    };
    let mut visited = std::collections::HashSet::new();
    apply_animation_group_template(state, child_id, inherits, &mut visited)?;
    crate::lua_api::globals::create_frame::apply_child_object_template(state, child_id, inherits)
}

fn apply_animation_group_template(
    state: &mut LuaState,
    child_id: u64,
    name: &str,
    visited: &mut std::collections::HashSet<String>,
) -> LuaResult<()> {
    let Some(template) = crate::xml::find_anim_group_template(name) else {
        return Ok(());
    };
    if !visited.insert(name.to_ascii_lowercase()) {
        return Ok(());
    }
    apply_animation_group_parents(state, child_id, template.inherits.as_deref(), visited)?;
    apply_animation_group_mixins(state, child_id, &template)?;
    apply_animation_group_looping(state, child_id, template.looping.as_deref())
}

fn apply_animation_group_parents(
    state: &mut LuaState,
    child_id: u64,
    inherits: Option<&str>,
    visited: &mut std::collections::HashSet<String>,
) -> LuaResult<()> {
    let Some(inherits) = inherits else {
        return Ok(());
    };
    for parent in inherits.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        apply_animation_group_template(state, child_id, parent, visited)?;
    }
    Ok(())
}

fn apply_animation_group_mixins(
    state: &mut LuaState,
    child_id: u64,
    template: &crate::xml::AnimationGroupXml,
) -> LuaResult<()> {
    let mixins = crate::xml::collect_anim_group_mixins(template);
    if mixins.is_empty() {
        return Ok(());
    }
    crate::lua_api::globals::create_frame::apply_frame_mixins(
        state,
        child_id,
        Some(&mixins.join(",")),
    )
}

fn apply_animation_group_looping(
    state: &mut LuaState,
    child_id: u64,
    looping: Option<&str>,
) -> LuaResult<()> {
    use crate::lua_api::animation::LoopType;
    let Some(looping) = looping else {
        return Ok(());
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(group_id) = sim.anim_frame_to_group.get(&child_id).copied()
        && let Some(group) = sim.animation_groups.get_mut(&group_id)
    {
        group.looping = LoopType::from_str(looping);
    }
    Ok(())
}

/// CreateAnimation([type [, name [, templateName]]]) -> animation
pub(in crate::lua_api::frame::methods::button_anchor_hierarchy) fn create_animation(
    state: &mut LuaState,
) -> LuaResult<u32> {
    let group_frame_id = frame_id_from_stack(state, 1)?;
    let anim_type_str = super::super::shared::opt_string(state, 2);
    let anim_name_raw: Option<String> = Option::<String>::from_stack(state, 3)?;
    let template_name = Option::<String>::from_stack(state, 4)?;
    let group_id = lookup_anim_group_id(state, group_frame_id)?;
    let template = super::templates::prepare_template(state, template_name.as_deref())?;
    let anim_type = AnimationType::from_str(anim_type_str.as_deref().unwrap_or("Animation"));
    let name = resolve_child_name(state, anim_name_raw, group_frame_id);
    let (child_id, anim) = build_animation_child(state, group_frame_id, name.clone(), anim_type)?;
    register_animation(
        state,
        group_frame_id,
        group_id,
        child_id,
        name.clone(),
        anim,
    )?;
    if let Some(name) = &name {
        bind_named_child_global(state, name, child_id)?;
    }
    let val = frame_ref(state, child_id)?;
    attach_animation_specific_methods(state, val, anim_type)?;
    super::templates::apply_template(state, template, val)?;
    state.push(val);
    Ok(1)
}

fn attach_animation_specific_methods(
    state: &mut LuaState,
    val: Val,
    anim_type: AnimationType,
) -> LuaResult<()> {
    match anim_type {
        AnimationType::VertexColor => {
            let Val::Table(table) = val else {
                return Err(runtime_error("VertexColor frame reference must be a table"));
            };
            super::super::register_animation_vertex_color(state, table)
        }
        AnimationType::Path => super::path::attach_path_methods(state, val),
        _ => super::transforms::attach_transform_methods(state, val, anim_type),
    }
}

fn lookup_anim_group_id(state: &mut LuaState, group_frame_id: u64) -> LuaResult<u64> {
    let sim = borrow_state(state)?;
    sim.anim_frame_to_group
        .get(&group_frame_id)
        .copied()
        .ok_or_else(|| runtime_error("CreateAnimation called on non-AnimationGroup"))
}

fn build_animation_child(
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
    let mut anim = AnimState::new(anim_type);
    anim.name = name;

    let mut sim = borrow_state_mut(state)?;
    sim.widgets.register(child);
    Ok((child_id, anim))
}

fn register_animation(
    state: &mut LuaState,
    group_frame_id: u64,
    group_id: u64,
    child_id: u64,
    _name: Option<String>,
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
