pub(super) use sim_loading::loader::xml_frame::setup::SetupFrame;
use sim_loading::loader::xml_frame::setup::fast_create_frame_profiling_enabled;
use sim_loading::loader::xml_frame::setup::fast_create_miss_reasons;
use sim_loading::loader::xml_frame::setup::fast_create_widget_type;
use sim_loading::loader::xml_frame::setup::parent_array_contains_child;
use sim_loading::loader::xml_frame::setup::record_fast_create_frame_profile;
use std::time::Instant;

use crate::loader::LoadTiming;
use crate::loader::error::LoadError;
use crate::loader::xml_frame_codegen::build_frame_lua_code;
use crate::loader::xml_lua_args::XmlLuaArgs;
use crate::lua_api::LoaderEnv;
use crate::lua_api::frame::methods::forbidden_aspects;
use crate::lua_api::globals::create_frame::warn_missing_templates;
use crate::lua_api::globals::real::source_location::record_element_line;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::methods::table_set;

/// Execute CreateFrame Lua, apply XML properties, and record setup timing.
pub(super) fn setup_frame(
    env: &LoaderEnv<'_>,
    timing: &mut LoadTiming,
    setup: SetupFrame<'_>,
) -> Result<u64, LoadError> {
    let setup_start = Instant::now();
    let previous_build_time = timing.frame_code_build_time;
    let frame_id = match exec_create_frame(env, &setup, timing) {
        Ok(frame_id) => frame_id,
        Err(error) => {
            return env.with_state(|state| {
                if let LoadError::Lua(message) = &error {
                    crate::lua_api::script_helpers::call_error_handler_state(state, message);
                }
                Err(error)
            });
        }
    };
    record_element_line(&mut env.state().borrow_mut(), frame_id, setup.frame);
    env.with_state(|state| {
        let prefix = setup.frame.inherited_node_prefix.as_deref();
        warn_missing_templates(state, setup.frame.inherits.as_deref(), prefix);
        Ok::<(), LoadError>(())
    })?;
    let code_build_time = timing.frame_code_build_time - previous_build_time;
    timing.frame_exec_lua_time += setup_start.elapsed().saturating_sub(code_build_time);
    let props_start = Instant::now();
    apply_xml_setup_properties(env, &setup, frame_id)?;
    timing.frame_apply_props_time += props_start.elapsed();
    timing.xml_frame_setup_time += setup_start.elapsed().saturating_sub(code_build_time);
    timing.frame_count += 1;
    Ok(frame_id)
}

fn apply_xml_setup_properties(
    env: &LoaderEnv<'_>,
    setup: &SetupFrame<'_>,
    frame_id: u64,
) -> Result<(), LoadError> {
    ensure_parent_refs_registered(env, setup, frame_id)?;
    apply_xml_properties_direct(
        env,
        frame_id,
        setup.frame,
        setup.inherits,
        setup.name_parent,
    )?;
    apply_intrinsic_property(env, setup.intrinsic_base, frame_id)
}

/// The parentKey and parentArray of the element go on the real parent. A frame without a parent
/// gives them to no object (clean-room answer 477, Q1).
fn ensure_parent_refs_registered(
    env: &LoaderEnv<'_>,
    setup: &SetupFrame<'_>,
    frame_id: u64,
) -> Result<(), LoadError> {
    if setup.frame.parent_key.is_none() && setup.frame.parent_array.is_none() {
        return Ok(());
    }
    let parent_id = env
        .state()
        .borrow()
        .widgets
        .get(frame_id)
        .and_then(|frame| frame.parent_id);
    let Some(parent_id) = parent_id else {
        return Ok(());
    };
    env.with_state(|state| register_parent_references_state(state, setup, parent_id, frame_id))
        .map_err(|error| LoadError::Lua(error.to_string()))
}

fn register_parent_references_state(
    state: &mut rilua::vm::state::LuaState,
    setup: &SetupFrame<'_>,
    parent_id: u64,
    frame_id: u64,
) -> Result<(), crate::Error> {
    if let Some(parent_key) = setup.frame.parent_key.as_deref() {
        crate::lua_api::globals::template::declare_parent_key(
            state, parent_id, parent_key, frame_id,
        )
        .map_err(|error| crate::Error::Other(error.to_string()))?;
    }
    if let Some(parent_array) = setup.frame.parent_array.as_deref()
        && !parent_array_contains_child(state, parent_id, parent_array, frame_id)?
    {
        crate::lua_api::globals::create_frame::append_parent_array_entry(
            state,
            parent_id,
            parent_array,
            frame_id,
        );
    }
    Ok(())
}

fn build_slow_creation_chunk(
    setup: &SetupFrame<'_>,
    timing: &mut LoadTiming,
) -> Option<(String, XmlLuaArgs)> {
    if can_fast_create_frame(setup) {
        return None;
    }
    let started = Instant::now();
    let mut args = XmlLuaArgs::default();
    let parent_ref_expr = args.bind_frame_id(setup.parent_id);
    let mut source = build_frame_lua_code(
        setup.widget_type,
        setup.name,
        setup.explicit_parent,
        setup.inherits,
        setup.frame,
        &parent_ref_expr,
        &mut args,
    );
    source.push_str("\nreturn frame");
    timing.frame_code_build_time += started.elapsed();
    Some((source, args))
}

/// Scope creation flags to the XML-owned instance, not its callbacks.
fn exec_create_frame(
    env: &LoaderEnv<'_>,
    setup: &SetupFrame<'_>,
    timing: &mut LoadTiming,
) -> Result<u64, LoadError> {
    let slow_source = build_slow_creation_chunk(setup, timing);
    let previous = install_xml_creation_flags(env, slow_source.is_some());
    let exec_result = match &slow_source {
        Some((source, args)) => execute_frame_creation_lua(env, setup.name, source, args),
        None => fast_create_frame(env, setup),
    };
    let mut state = env.state().borrow_mut();
    (
        state.suppress_runtime_on_load_depth,
        state.defer_xml_frame_anchors,
    ) = previous;
    exec_result
}

fn install_xml_creation_flags(env: &LoaderEnv<'_>, uses_lua: bool) -> (u32, bool) {
    let mut state = env.state().borrow_mut();
    let previous = (
        state.suppress_runtime_on_load_depth,
        state.defer_xml_frame_anchors,
    );
    // Direct construction already passes fire_on_load=false explicitly.
    // Generated Lua consumes this marker when registering its root frame.
    state.suppress_runtime_on_load_depth = u32::from(uses_lua);
    state.defer_xml_frame_anchors = true;
    previous
}

fn can_fast_create_frame(setup: &SetupFrame<'_>) -> bool {
    let scripts = setup.frame.scripts_merged();
    let scripts_need_slow_path = scripts.as_ref().is_some_and(|scripts| {
        !crate::lua_api::globals::create_frame::scripts_support_fast_install(scripts)
    });
    let miss_reasons = fast_create_miss_reasons(setup, scripts_need_slow_path);

    if !fast_create_frame_profiling_enabled() {
        return miss_reasons.is_empty();
    }

    let miss_body = fast_create_script_miss_body(setup, scripts_need_slow_path);
    record_fast_create_frame_profile(&miss_reasons, miss_body.as_deref());
    miss_reasons.is_empty()
}

fn fast_create_script_miss_body(
    setup: &SetupFrame<'_>,
    scripts_need_slow_path: bool,
) -> Option<String> {
    if !scripts_need_slow_path {
        return None;
    }
    setup.frame.scripts_merged().and_then(|scripts| {
        crate::lua_api::globals::create_frame::first_fast_install_miss(&scripts)
    })
}

fn execute_frame_creation_lua(
    env: &LoaderEnv<'_>,
    name: &str,
    source: &str,
    args: &XmlLuaArgs,
) -> Result<u64, LoadError> {
    let results = env
        .exec_generated(
            source,
            &args.values,
            crate::loader::helpers::XML_HELPER_LOCALS,
        )
        .map_err(|error| LoadError::Lua(format!("Failed to create frame {name}: {error}")))?;
    let Some(frame) = results.into_iter().next() else {
        return Err(LoadError::Lua(format!(
            "CreateFrame returned no frame for XML frame {name}"
        )));
    };
    env.with_state(|state| {
        crate::lua_api::methods::extract_frame_id(state, frame).ok_or_else(|| {
            crate::Error::Other(format!("CreateFrame returned no frame identity for {name}"))
        })
    })
    .map_err(|error| LoadError::Lua(error.to_string()))
}

fn fast_create_frame(env: &LoaderEnv<'_>, setup: &SetupFrame<'_>) -> Result<u64, LoadError> {
    env.with_state(|state| {
        let widget_type = fast_create_widget_type(setup.widget_type)?;
        let parent_id = setup.parent_id;
        let frame_id = create_fast_frame_instance(state, setup, widget_type, parent_id)?;
        crate::lua_api::globals::create_frame::clear_xml_creation_context(state)?;

        apply_fast_frame_templates(state, setup, frame_id)?;
        attach_fast_frame_to_parent(state, setup, parent_id, frame_id)?;
        apply_fast_frame_scripts(state, setup, frame_id)?;

        Ok::<u64, crate::Error>(frame_id)
    })
    .map_err(|error| LoadError::Lua(format!("Failed to create frame {}: {}", setup.name, error)))
}

fn create_fast_frame_instance(
    state: &mut rilua::vm::state::LuaState,
    setup: &SetupFrame<'_>,
    widget_type: crate::widget::WidgetType,
    parent_id: u64,
) -> Result<u64, crate::Error> {
    let frame_id = crate::lua_api::globals::create_frame::create_frame_instance(
        state,
        widget_type,
        setup.widget_type,
        crate::loader::helpers::xml_frame_name(setup.frame, setup.name).map(str::to_owned),
        Some(parent_id),
        true,
        setup.frame.xml_id,
    )?;
    Ok(frame_id)
}

fn apply_fast_frame_templates(
    state: &mut rilua::vm::state::LuaState,
    setup: &SetupFrame<'_>,
    frame_id: u64,
) -> Result<(), crate::Error> {
    crate::lua_api::globals::create_frame::apply_runtime_template_chain_with_frame_overrides(
        state,
        frame_id,
        (!setup.inherits.is_empty()).then_some(setup.inherits),
        false,
        setup.frame,
    )
    .map_err(|error| crate::Error::Other(error.to_string()))
}

fn attach_fast_frame_to_parent(
    state: &mut rilua::vm::state::LuaState,
    setup: &SetupFrame<'_>,
    parent_id: u64,
    frame_id: u64,
) -> Result<(), crate::Error> {
    if let Some(parent_key) = setup.frame.parent_key.as_deref() {
        crate::lua_api::globals::template::declare_parent_key(
            state, parent_id, parent_key, frame_id,
        )
        .map_err(|error| crate::Error::Other(error.to_string()))?;
    }

    if let Some(parent_array) = setup.frame.parent_array.as_deref() {
        crate::lua_api::globals::create_frame::append_parent_array_entry(
            state,
            parent_id,
            parent_array,
            frame_id,
        );
    }

    Ok(())
}

fn apply_fast_frame_scripts(
    state: &mut rilua::vm::state::LuaState,
    setup: &SetupFrame<'_>,
    frame_id: u64,
) -> Result<(), crate::Error> {
    if let Some(scripts) = setup.frame.scripts_merged() {
        crate::lua_api::globals::create_frame::apply_template_scripts(state, frame_id, &scripts)
            .map_err(|error| crate::Error::Other(error.to_string()))?;
    }

    Ok(())
}

/// Set declarative frame properties directly in Rust after the Lua CreateFrame chunk.
fn apply_xml_properties_direct(
    env: &LoaderEnv<'_>,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
    inherits: &str,
    name_parent: &str,
) -> Result<(), LoadError> {
    use crate::lua_api::globals::template::direct;
    let state = env.state();
    apply_xml_geometry_and_visibility(env, frame_id, frame, inherits, name_parent)?;
    apply_xml_input_properties(env, frame_id, frame, inherits);
    direct::apply_xml_clips_children(state, frame_id, frame, inherits);
    direct::apply_xml_text_insets(state, frame_id, frame, inherits);
    #[cfg(feature = "client-wrath")]
    crate::wrath::backdrop::apply_xml_backdrop(state, frame_id, frame, inherits);
    direct::apply_xml_protected(state, frame_id, frame, inherits);
    direct::apply_xml_id(state, frame_id, frame);
    direct::apply_xml_editbox_attributes(state, frame_id, frame, inherits);
    direct::apply_xml_message_frame_attributes(state, frame_id, frame, inherits);
    direct::apply_xml_orientation(state, frame_id, frame, inherits);
    direct::apply_xml_widget_values(state, frame_id, frame, inherits);
    direct::apply_xml_statusbar_fill(state, frame_id, frame, inherits);
    apply_xml_on_update_mode(env, frame_id, frame)?;
    apply_xml_forbidden_aspects(env, frame_id, frame)
}

fn apply_xml_geometry_and_visibility(
    env: &LoaderEnv<'_>,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
    inherits: &str,
    name_parent: &str,
) -> Result<(), LoadError> {
    use crate::lua_api::globals::template::direct;
    let state = env.state();
    direct::apply_xml_size(state, frame_id, frame, inherits);
    env.with_state(|lua| direct::apply_xml_points(lua, frame_id, frame, inherits, name_parent))
        .map_err(|error| LoadError::Lua(error.to_string()))?;
    for warning in &frame.dynamic_intrinsic_warnings {
        state
            .borrow_mut()
            .queue_operation_warning(format!("Unknown frame type: {warning}"));
    }
    direct::apply_xml_frame_strata(state, frame_id, frame, inherits);
    direct::apply_xml_frame_level(state, frame_id, frame, inherits);
    apply_xml_hidden_with_child_on_show(env, frame_id, frame, inherits)?;
    direct::apply_xml_roleset(state, frame_id, frame, inherits);
    direct::apply_xml_alpha(state, frame_id, frame, inherits);
    direct::apply_xml_scale(state, frame_id, frame, inherits);
    Ok(())
}

fn apply_xml_hidden_with_child_on_show(
    env: &LoaderEnv<'_>,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
    inherits: &str,
) -> Result<(), LoadError> {
    use crate::lua_api::frame::methods::core_state::visibility::apply_xml_node_visibility;
    let _xml_load_addon_guard = crate::loader::enter_xml_load_addon_context(env);
    env.with_state(|state| apply_xml_node_visibility(state, env.state(), frame_id, frame, inherits))
        .map_err(|error| LoadError::Lua(error.to_string()))
}

fn apply_xml_input_properties(
    env: &LoaderEnv<'_>,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
    inherits: &str,
) {
    use crate::lua_api::globals::template::direct;
    let state = env.state();
    // The template chain pass already applied the flags of the inherited nodes.
    direct::apply_node_flags(&mut state.borrow_mut(), frame_id, frame);
    if let Some(scripts) = frame.scripts_merged() {
        crate::lua_api::frame::methods::text_attribute_event::script_input::switch_on_xml_script_input(
            &mut state.borrow_mut(),
            frame_id,
            &scripts,
        );
    }
    direct::apply_xml_motion_scripts_while_disabled(state, frame_id, frame, inherits);
    direct::apply_xml_register_for_clicks(state, frame_id, frame, inherits);
    direct::apply_xml_propagate_mouse_input(state, frame_id, frame, inherits);
    direct::apply_xml_propagation_flags(state, frame_id, frame, inherits);
}

fn apply_xml_on_update_mode(
    env: &LoaderEnv<'_>,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
) -> Result<(), LoadError> {
    let Some(name) = frame.on_update_mode.as_deref() else {
        return Ok(());
    };
    let mode = crate::c_api::on_update_modes::OnUpdateMode::from_xml_name(name)
        .ok_or_else(|| LoadError::Lua(format!("invalid XML onUpdateMode: {name}")))?;
    env.with_state(|state| {
        let frame = frame_ref(state, frame_id)?;
        table_set(state, frame, "__onUpdateMode", mode.value());
        borrow_state_mut(state)?.on_update_frames.request(frame_id);
        Ok::<(), crate::Error>(())
    })
    .map_err(|error| LoadError::Lua(error.to_string()))
}

fn apply_xml_forbidden_aspects(
    env: &LoaderEnv<'_>,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
) -> Result<(), LoadError> {
    env.with_state(|state| {
        let result = forbidden_aspects::apply_xml_forbidden_aspects(state, frame_id, frame);
        if let Err(error) = &result {
            crate::lua_api::script_helpers::call_error_handler_state(state, &error.to_string());
        }
        result
    })
    .map_err(|error| LoadError::Lua(error.to_string()))
}

/// Set the `intrinsic` property on intrinsic frames (e.g. frame.intrinsic = "DropdownButton").
fn apply_intrinsic_property(
    env: &LoaderEnv<'_>,
    intrinsic_base: Option<&str>,
    frame_id: u64,
) -> Result<(), LoadError> {
    let Some(base) = intrinsic_base else {
        return Ok(());
    };
    env.with_state(|state| crate::lua_api::globals::template::set_intrinsic(state, frame_id, base))
        .map_err(|error| LoadError::Lua(error.to_string()))
}
