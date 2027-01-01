//! Validate factory templates before allocation and apply them after registration.
pub(super) use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::animations::templates::FactoryTemplate;
pub(super) use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::animations::templates::apply_template;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::animations::templates::compile_template;
pub(super) use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::animations::templates::find_factory_template;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::animations::templates::run_template_chunk;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::animations::templates::warn_factory_parent;
use crate::loader::helpers_anim::{
    generate_animation_attributes_code, generate_animation_content_code,
    generate_animation_group_template_code, generate_animation_on_load_code,
};
use crate::lua_api::animation::AnimationType;
use crate::lua_api::globals::create_frame::validate_optional_child_template;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::xml::animation_factory_layers;
use crate::xml::animation_template_name;
use crate::xml::find_animation_factory_node;
use rilua::vm::state::LuaState;
use rilua::Function;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;

pub(super) fn apply_factory_template(
    state: &mut LuaState,
    template: FactoryTemplate,
    animation: Val,
    anim_type: AnimationType,
) -> LuaResult<()> {
    let layers = animation_factory_layers(&template.key, &template.node);
    let attributes = compile_template(
        state,
        &generate_animation_attributes_code(&layers, anim_type),
    )?;
    run_template_chunk(state, attributes, animation)?;
    apply_factory_node(state, &template, animation)?;
    let on_load = compile_template(state, &generate_animation_on_load_code())?;
    run_template_chunk(state, on_load, animation)
}

fn apply_factory_node(
    state: &mut LuaState,
    template: &FactoryTemplate,
    animation: Val,
) -> LuaResult<()> {
    borrow_state_mut(state)?
        .active_animation_template_nodes
        .insert(template.key.clone());
    let result = apply_factory_node_content(state, template, animation);
    borrow_state_mut(state)?
        .active_animation_template_nodes
        .remove(&template.key);
    result
}

fn apply_factory_node_content(
    state: &mut LuaState,
    template: &FactoryTemplate,
    animation: Val,
) -> LuaResult<()> {
    if let Some(name) = animation_template_name(template.node.inherits.as_deref()) {
        apply_factory_parent(state, name, animation)?;
    }
    let code = generate_animation_content_code(&template.node);
    let function = compile_template(state, &code)?;
    run_template_chunk(state, function, animation)
}

fn apply_factory_parent(state: &mut LuaState, name: &str, animation: Val) -> LuaResult<()> {
    let key = name.to_ascii_lowercase();
    if borrow_state(state)?
        .active_animation_template_nodes
        .contains(&key)
    {
        return warn_factory_parent(state, "Recursively", name);
    }
    let Some(node) = find_animation_factory_node(name) else {
        return warn_factory_parent(state, "Couldn't find", name);
    };
    apply_factory_node(state, &FactoryTemplate { key, node }, animation)
}

pub(super) fn prepare_group_template(
    state: &mut LuaState,
    name: Option<&str>,
) -> LuaResult<Option<Function>> {
    let Some(name) = validate_optional_child_template(state, name)? else {
        return Ok(None);
    };
    let code = generate_animation_group_template_code(name).map_err(runtime_error)?;
    compile_template(state, &code).map(Some)
}
