//! Resolve and compile virtual animation properties before allocating the instance.
use crate::lua_api::globals::create_frame::validate_optional_child_template;
use rilua::vm::state::LuaState;
use rilua::{Function, LuaResult, Val, runtime_error};

pub(super) fn prepare_template(
    state: &mut LuaState,
    name: Option<&str>,
) -> LuaResult<Option<Function>> {
    compile_template(
        state,
        name,
        crate::loader::helpers_anim::generate_animation_template_code,
    )
}

pub(super) fn prepare_group_template(
    state: &mut LuaState,
    name: Option<&str>,
) -> LuaResult<Option<Function>> {
    compile_template(
        state,
        name,
        crate::loader::helpers_anim::generate_animation_group_template_code,
    )
}

fn compile_template(
    state: &mut LuaState,
    name: Option<&str>,
    generate_code: fn(&str) -> Result<String, String>,
) -> LuaResult<Option<Function>> {
    let Some(name) = validate_optional_child_template(state, name)? else {
        return Ok(None);
    };
    let code = generate_code(name).map_err(runtime_error)?;
    let saved_slots = state.global_slots.take();
    let function = crate::loader::chunk_cache::load_chunk(state, &code, "animation-template")
        .map_err(|error| runtime_error(error.to_string()));
    state.global_slots = saved_slots;
    let function = function?;
    crate::lua_api::loader_env::apply_loading_scoped_fenv_state(state, &function)
        .map_err(|error| runtime_error(error.to_string()))?;
    Ok(Some(function))
}

pub(super) fn apply_template(
    state: &mut LuaState,
    function: Option<Function>,
    animation: Val,
) -> LuaResult<()> {
    if let Some(function) = function {
        let evaluate =
            crate::lua_api::globals::loader_script_bindings::evaluate_xml_wrapper_value(state);
        crate::lua_api::script_helpers::call_void_function_state(
            state,
            Val::Function(function.gc_ref()),
            &[animation, evaluate],
        )
        .map_err(runtime_error)?;
    }
    Ok(())
}
