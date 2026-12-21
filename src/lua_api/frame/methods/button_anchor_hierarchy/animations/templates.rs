//! Validate factory templates before allocation and apply them after registration.
use std::collections::HashSet;

use crate::loader::helpers_anim::{
    generate_animation_group_template_code, generate_animation_on_load_code,
    generate_animation_template_code,
};
use crate::lua_api::globals::create_frame::validate_optional_child_template;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::warnings::queue_operation_warning_state;
use crate::xml::{AnimationXml, find_animation_factory_node, xml_template_names};
use rilua::vm::state::LuaState;
use rilua::{Function, LuaError, LuaResult, Val, runtime_error};

pub(super) struct FactoryTemplate {
    key: String,
    node: AnimationXml,
    inherited: Vec<FactoryEdge>,
}

enum FactoryEdge {
    Node(Box<FactoryTemplate>),
    Cycle(String),
}

pub(super) fn find_factory_template(
    state: &LuaState,
    group_id: u64,
    name: Option<String>,
) -> LuaResult<Option<FactoryTemplate>> {
    let Some(name) = name else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    let key = name.to_ascii_lowercase();
    let group = sim
        .animation_groups
        .get(&group_id)
        .and_then(|g| g.name.as_deref());
    let Some(node) = find_animation_factory_node(&name) else {
        return Err(factory_entry_error(state, group, "Couldn't find", &name));
    };
    if sim.active_animation_template_nodes.contains(&key) {
        return Err(factory_entry_error(state, group, "Recursively", &name));
    }
    let mut active = sim.active_animation_template_nodes.clone();
    resolve_factory_template(key, node, &mut active).map(Some)
}

fn resolve_factory_template(
    key: String,
    node: AnimationXml,
    active: &mut HashSet<String>,
) -> LuaResult<FactoryTemplate> {
    active.insert(key.clone());
    let inherited = xml_template_names(node.inherits.as_deref())
        .map(|name| resolve_factory_edge(name, active))
        .collect::<LuaResult<_>>()?;
    active.remove(&key);
    Ok(FactoryTemplate {
        key,
        node,
        inherited,
    })
}

fn resolve_factory_edge(name: &str, active: &mut HashSet<String>) -> LuaResult<FactoryEdge> {
    let key = name.to_ascii_lowercase();
    if active.contains(&key) {
        return Ok(FactoryEdge::Cycle(name.to_owned()));
    }
    // Missing descendants: simulator policy; native UNKNOWN (clean-room 43b pending).
    let node = find_animation_factory_node(name)
        .ok_or_else(|| runtime_error(format!("unknown animation template: {name}")))?;
    let template = resolve_factory_template(key, node, active)?;
    Ok(FactoryEdge::Node(Box::new(template)))
}

fn factory_entry_error(
    state: &LuaState,
    group: Option<&str>,
    reason: &str,
    name: &str,
) -> LuaError {
    let group = group.unwrap_or("AnimationGroup");
    let taint = rilua::api::stack_taint_origin(state)
        .map(|origin| format!("\nLua Taint: {origin}"))
        .unwrap_or_default();
    runtime_error(format!(
        "{group}:CreateAnimation(): {reason} inherited node \"{name}\"{taint}"
    ))
}

pub(super) fn apply_factory_template(
    state: &mut LuaState,
    template: FactoryTemplate,
    animation: Val,
) -> LuaResult<()> {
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
    let result = apply_factory_node_properties(state, template, animation);
    borrow_state_mut(state)?
        .active_animation_template_nodes
        .remove(&template.key);
    result
}

fn apply_factory_node_properties(
    state: &mut LuaState,
    template: &FactoryTemplate,
    animation: Val,
) -> LuaResult<()> {
    for edge in &template.inherited {
        match edge {
            FactoryEdge::Node(parent) => apply_factory_node(state, parent, animation)?,
            FactoryEdge::Cycle(name) => {
                queue_operation_warning_state(state, format!("Recursively inherited node: {name}"));
            }
        }
    }
    let code = generate_animation_template_code(&template.node);
    let function = compile_template(state, &code)?;
    run_template_chunk(state, function, animation)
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

fn compile_template(state: &mut LuaState, code: &str) -> LuaResult<Function> {
    let saved_slots = state.global_slots.take();
    let function = crate::loader::chunk_cache::load_chunk(state, code, "animation-template")
        .map_err(|error| runtime_error(error.to_string()));
    state.global_slots = saved_slots;
    let function = function?;
    crate::lua_api::loader_env::apply_loading_scoped_fenv_state(state, &function)
        .map_err(|error| runtime_error(error.to_string()))?;
    Ok(function)
}

pub(super) fn apply_template(
    state: &mut LuaState,
    function: Option<Function>,
    animation: Val,
) -> LuaResult<()> {
    if let Some(function) = function {
        run_template_chunk(state, function, animation)?;
    }
    Ok(())
}

fn run_template_chunk(state: &mut LuaState, function: Function, animation: Val) -> LuaResult<()> {
    let evaluate =
        crate::lua_api::globals::loader_script_bindings::evaluate_xml_wrapper_value(state);
    crate::lua_api::script_helpers::call_void_function_state(
        state,
        Val::Function(function.gc_ref()),
        &[animation, evaluate],
    )
    .map_err(runtime_error)
}
