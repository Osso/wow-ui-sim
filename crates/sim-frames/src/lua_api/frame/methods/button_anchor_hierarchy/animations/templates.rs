use crate::lua_api::methods::borrow_state;
use crate::lua_api::warnings::queue_operation_warning_state;
use crate::xml::AnimationXml;
use crate::xml::find_animation_factory_node;
use rilua::vm::state::LuaState;
use rilua::{Function, LuaError, LuaResult, Val, runtime_error};

pub struct FactoryTemplate {
    pub key: String,
    pub node: AnimationXml,
}

pub fn find_factory_template(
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
    Ok(Some(FactoryTemplate { key, node }))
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

pub fn warn_factory_parent(state: &mut LuaState, reason: &str, name: &str) -> LuaResult<()> {
    queue_operation_warning_state(state, format!("{reason} inherited node: {name}"));
    Ok(())
}

pub fn compile_template(state: &mut LuaState, code: &str) -> LuaResult<Function> {
    let saved_slots = state.global_slots.take();
    let function = crate::loader::chunk_cache::load_chunk(state, code, "animation-template")
        .map_err(|error| runtime_error(error.to_string()));
    state.global_slots = saved_slots;
    let function = function?;
    crate::lua_api::loader_env::apply_loading_scoped_fenv_state(state, &function)
        .map_err(|error| runtime_error(error.to_string()))?;
    Ok(function)
}

pub fn apply_template(
    state: &mut LuaState,
    function: Option<Function>,
    animation: Val,
) -> LuaResult<()> {
    if let Some(function) = function {
        run_template_chunk(state, function, animation)?;
    }
    Ok(())
}

pub fn run_template_chunk(
    state: &mut LuaState,
    function: Function,
    animation: Val,
) -> LuaResult<()> {
    let args =
        crate::lua_api::globals::loader_script_bindings::xml_chunk_arguments(state, animation)?;
    crate::lua_api::script_helpers::call_void_function_state(
        state,
        Val::Function(function.gc_ref()),
        &args,
    )
    .map_err(runtime_error)
}
