use crate::lua_api::animation::AnimationType;
use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_api::methods::frame_ref;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::animations::creation::build_animation_child;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::animations::creation::lookup_anim_group_id;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::animations::creation::register_animation;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::animations::creation::register_animation_group;

use super::super::font_strings::resolve_child_name;
use super::super::shared::{bind_named_animation_global, bind_named_child_global};

// ── Creation ──────────────────────────────────────────────────────────────────

/// CreateAnimationGroup([name [, inherits]]) -> animationGroup
pub(crate) fn create_animation_group(state: &mut LuaState) -> LuaResult<u32> {
    let parent_id = frame_id_from_stack(state, 1)?;
    let name_raw = Option::<String>::from_stack(state, 2)?;
    let template_name = Option::<String>::from_stack(state, 3)?;
    let template = super::templates::prepare_group_template(state, template_name.as_deref())?;
    let name = resolve_child_name(state, name_raw, parent_id);
    let child_id = register_animation_group(state, parent_id, name.as_deref())?;
    if let Some(name) = name.as_deref() {
        bind_named_child_global(state, name, child_id)?;
    }
    let val = frame_ref(state, child_id)?;
    state.push(val);
    super::templates::apply_template(state, template, val)?;
    Ok(1)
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
    let template = super::templates::find_factory_template(state, group_id, template_name)?;
    let anim_type = AnimationType::from_lua_name(anim_type_str.as_deref().unwrap_or("Animation"));
    let name = resolve_child_name(state, anim_name_raw, group_frame_id);
    let (child_id, anim) = build_animation_child(state, group_frame_id, name.clone(), anim_type)?;
    register_animation(state, group_frame_id, group_id, child_id, anim)?;
    if let Some(name) = &name {
        bind_named_animation_global(state, name, child_id)?;
    }
    let val = frame_ref(state, child_id)?;
    if let Some(template) = template {
        super::templates::apply_factory_template(state, template, val, anim_type)?;
    }
    state.push(val);
    Ok(1)
}
