//! Frame setup: CreateFrame execution, XML property application, error propagation.

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use crate::loader::LoadTiming;
use crate::loader::error::LoadError;
use crate::loader::helpers::lua_frame_ref_by_id;
use crate::loader::xml_frame_codegen::build_frame_lua_code;
use crate::lua_api::LoaderEnv;
use crate::lua_api::frame::methods::forbidden_aspects;
use crate::lua_api::methods::{frame_ref, table_get, table_set};
use rilua::Val;

pub(super) struct SetupFrame<'a> {
    pub(super) widget_type: &'a str,
    pub(super) name: &'a str,
    pub(super) explicit_parent: Option<&'a str>,
    pub(super) frame: &'a crate::xml::FrameXml,
    pub(super) inherits: &'a str,
    pub(super) parent: &'a str,
    /// `$parent` text for the name and the anchors of the frame itself.
    pub(super) name_parent: &'a str,
    pub(super) parent_id: u64,
    pub(super) intrinsic_base: Option<&'a str>,
}

#[derive(Default)]
struct FastCreateFrameProfile {
    fast_hits: u64,
    slow_fallbacks: u64,
    miss_reasons: BTreeMap<&'static str, u64>,
    miss_bodies: BTreeMap<String, u64>,
}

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
    crate::lua_api::globals::template::direct::apply_xml_enable_mouse_motion(
        env.state(),
        frame_id,
        setup.frame,
        setup.inherits,
    );
    apply_intrinsic_property(env, setup.intrinsic_base, frame_id);
    Ok(())
}

fn ensure_parent_refs_registered(
    env: &LoaderEnv<'_>,
    setup: &SetupFrame<'_>,
    frame_id: u64,
) -> Result<(), LoadError> {
    if setup.frame.parent_key.is_none() && setup.frame.parent_array.is_none() {
        return Ok(());
    }
    env.with_state(|state| register_parent_references_state(state, setup, frame_id))
        .map_err(|error| LoadError::Lua(error.to_string()))
}

fn register_parent_references_state(
    state: &mut rilua::vm::state::LuaState,
    setup: &SetupFrame<'_>,
    frame_id: u64,
) -> Result<(), crate::Error> {
    let parent_id = setup.parent_id;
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

fn parent_array_contains_child(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
    key: &str,
    child_id: u64,
) -> Result<bool, crate::Error> {
    let parent =
        frame_ref(state, parent_id).map_err(|error| crate::Error::Other(error.to_string()))?;
    let Val::Table(array_ref) = table_get(state, parent, key) else {
        return Ok(false);
    };
    Ok(state
        .gc
        .tables
        .get(array_ref)
        .map(|table| {
            table.array_slice().iter().copied().any(|entry| {
                crate::lua_api::methods::extract_frame_id(state, entry) == Some(child_id)
            })
        })
        .unwrap_or(false))
}

fn build_slow_creation_chunk(setup: &SetupFrame<'_>, timing: &mut LoadTiming) -> Option<String> {
    if can_fast_create_frame(setup) {
        return None;
    }
    let started = Instant::now();
    let parent_ref_expr = lua_frame_ref_by_id(setup.parent_id);
    let mut source = build_frame_lua_code(
        setup.widget_type,
        setup.name,
        setup.explicit_parent,
        setup.inherits,
        setup.frame,
        setup.parent,
        &parent_ref_expr,
    );
    source.push_str("\nreturn frame");
    timing.frame_code_build_time += started.elapsed();
    Some(source)
}

/// Scope creation flags to the XML-owned instance, not its callbacks.
fn exec_create_frame(
    env: &LoaderEnv<'_>,
    setup: &SetupFrame<'_>,
    timing: &mut LoadTiming,
) -> Result<u64, LoadError> {
    let slow_source = build_slow_creation_chunk(setup, timing);
    let previous = install_xml_creation_flags(env, slow_source.is_some());
    let exec_result = match slow_source.as_deref() {
        Some(source) => execute_frame_creation_lua(env, setup.name, source),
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

fn fast_create_miss_reasons(
    setup: &SetupFrame<'_>,
    scripts_need_slow_path: bool,
) -> Vec<&'static str> {
    let mut miss_reasons = Vec::new();
    append_fast_create_miss_reasons(setup, scripts_need_slow_path, &mut miss_reasons);
    miss_reasons
}

fn append_fast_create_miss_reasons(
    setup: &SetupFrame<'_>,
    scripts_need_slow_path: bool,
    miss_reasons: &mut Vec<&'static str>,
) {
    append_fast_create_parent_misses(setup, miss_reasons);
    append_fast_create_xml_misses(setup, miss_reasons);
    if scripts_need_slow_path {
        miss_reasons.push("scripts");
    }
}

fn append_fast_create_parent_misses(setup: &SetupFrame<'_>, miss_reasons: &mut Vec<&'static str>) {
    if setup.explicit_parent.is_none() {
        miss_reasons.push("no_explicit_parent");
    }
    if setup.name == setup.parent {
        miss_reasons.push("root_frame_reuse");
    }
}

fn append_fast_create_xml_misses(setup: &SetupFrame<'_>, miss_reasons: &mut Vec<&'static str>) {
    if setup.frame.xml_attributes().is_some() {
        miss_reasons.push("xml_attributes");
    }
    if setup.frame.mixins().is_some() {
        miss_reasons.push("mixins_block");
    }
    if setup.frame.key_values().is_some() {
        miss_reasons.push("key_values");
    }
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
) -> Result<u64, LoadError> {
    let results = env
        .exec_with_result(source)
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
        apply_fast_frame_mixins_and_scripts(state, setup, frame_id)?;

        Ok::<u64, crate::Error>(frame_id)
    })
    .map_err(|error| LoadError::Lua(format!("Failed to create frame {}: {}", setup.name, error)))
}

fn fast_create_widget_type(widget_type: &str) -> Result<crate::widget::WidgetType, crate::Error> {
    crate::widget::WidgetType::from_str(widget_type)
        .ok_or_else(|| crate::Error::Other(format!("unknown widget type '{}'", widget_type)))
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

fn apply_fast_frame_mixins_and_scripts(
    state: &mut rilua::vm::state::LuaState,
    setup: &SetupFrame<'_>,
    frame_id: u64,
) -> Result<(), crate::Error> {
    crate::lua_api::globals::create_frame::apply_frame_mixins(
        state,
        frame_id,
        setup.frame.combined_mixin().as_deref(),
    )
    .map_err(|error| crate::Error::Other(error.to_string()))?;
    if let Some(mixins) = setup.frame.mixins() {
        for mixin in &mixins.entries {
            crate::lua_api::globals::create_frame::apply_frame_mixin(
                state,
                frame_id,
                &mixin.key,
                mixin.source.as_deref(),
            )
            .map_err(|error| crate::Error::Other(error.to_string()))?;
        }
    }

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
    direct::apply_xml_render_group_flags(state, frame_id, frame, inherits);
    direct::apply_xml_hit_rect_insets(state, frame_id, frame);
    direct::apply_xml_text_insets(state, frame_id, frame, inherits);
    #[cfg(feature = "client-wrath")]
    crate::wrath::backdrop::apply_xml_backdrop(state, frame_id, frame, inherits);
    direct::apply_xml_clamped_to_screen(state, frame_id, frame, inherits);
    direct::apply_xml_protected(state, frame_id, frame, inherits);
    direct::apply_xml_id(state, frame_id, frame);
    direct::apply_xml_editbox_attributes(state, frame_id, frame, inherits);
    direct::apply_xml_message_frame_attributes(state, frame_id, frame, inherits);
    direct::apply_xml_orientation(state, frame_id, frame, inherits);
    direct::apply_xml_widget_values(state, frame_id, frame, inherits);
    direct::apply_xml_statusbar_rotation(state, frame_id, frame, inherits);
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
    direct::apply_xml_set_all_points(state, frame_id, frame, inherits);
    direct::apply_xml_anchors(state, frame_id, frame, inherits, name_parent);
    for warning in &frame.dynamic_intrinsic_warnings {
        state
            .borrow_mut()
            .queue_operation_warning(format!("Unknown frame type: {warning}"));
    }
    direct::apply_xml_frame_strata(state, frame_id, frame, inherits);
    direct::apply_xml_frame_level(state, frame_id, frame, inherits);
    apply_xml_hidden_with_child_on_show(env, frame_id, frame, inherits)?;
    direct::apply_xml_toplevel(state, frame_id, frame, inherits);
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
    use crate::lua_api::frame::methods::core_state::visibility::apply_xml_node_hidden;
    let _xml_load_addon_guard = crate::loader::enter_xml_load_addon_context(env);
    env.with_state(|state| apply_xml_node_hidden(state, env.state(), frame_id, frame, inherits))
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
    direct::apply_xml_enable_mouse(state, frame_id, frame, inherits);
    if let Some(scripts) = frame.scripts_merged() {
        direct::apply_xml_mouse_wheel_script(state, frame_id, &scripts);
    }
    direct::apply_xml_motion_scripts_while_disabled(state, frame_id, frame, inherits);
    direct::apply_xml_register_for_clicks(state, frame_id, frame, inherits);
    direct::apply_xml_enable_keyboard(state, frame_id, frame, inherits);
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
fn apply_intrinsic_property(env: &LoaderEnv<'_>, intrinsic_base: Option<&str>, frame_id: u64) {
    if let Some(base) = intrinsic_base {
        let _ = env.with_state(|state| {
            crate::lua_api::globals::template::set_intrinsic(state, frame_id, base);
            Ok::<(), crate::Error>(())
        });
    }
}

fn fast_create_frame_profiling_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("WOW_SIM_PROFILE_XML_FAST_PATH").is_ok())
}

fn fast_create_frame_profile() -> &'static Mutex<FastCreateFrameProfile> {
    static PROFILE: OnceLock<Mutex<FastCreateFrameProfile>> = OnceLock::new();
    PROFILE.get_or_init(|| Mutex::new(FastCreateFrameProfile::default()))
}

fn record_fast_create_frame_profile(miss_reasons: &[&'static str], miss_body: Option<&str>) {
    if !fast_create_frame_profiling_enabled() {
        return;
    }
    let Ok(mut profile) = fast_create_frame_profile().lock() else {
        return;
    };
    if miss_reasons.is_empty() {
        profile.fast_hits += 1;
        return;
    }
    profile.slow_fallbacks += 1;
    for reason in miss_reasons {
        *profile.miss_reasons.entry(reason).or_default() += 1;
    }
    if let Some(miss_body) = miss_body {
        *profile
            .miss_bodies
            .entry(miss_body.to_string())
            .or_default() += 1;
    }
}

pub(super) fn fast_create_frame_profile_report() -> Option<String> {
    if !fast_create_frame_profiling_enabled() {
        return None;
    }
    let Ok(profile) = fast_create_frame_profile().lock() else {
        return None;
    };
    let total = profile.fast_hits + profile.slow_fallbacks;
    if total == 0 {
        return Some("xml fast path: no frames recorded".to_string());
    }

    let mut reasons = profile
        .miss_reasons
        .iter()
        .map(|(reason, count)| (*reason, *count))
        .collect::<Vec<_>>();
    reasons.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

    let top = reasons
        .into_iter()
        .take(8)
        .map(|(reason, count)| format!("{reason}={count}"))
        .collect::<Vec<_>>()
        .join(", ");

    Some(format!(
        "xml fast path: hits={} slow={} total={} misses: {}",
        profile.fast_hits,
        profile.slow_fallbacks,
        total,
        if top.is_empty() {
            "none".to_string()
        } else {
            top
        }
    ))
}

pub(super) fn fast_create_frame_profile_body_report() -> Option<String> {
    if !fast_create_frame_profiling_enabled() {
        return None;
    }
    let Ok(profile) = fast_create_frame_profile().lock() else {
        return None;
    };
    if profile.miss_bodies.is_empty() {
        return None;
    }
    let mut bodies = profile
        .miss_bodies
        .iter()
        .map(|(body, count)| (body.as_str(), *count))
        .collect::<Vec<_>>();
    bodies.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    let top = bodies
        .into_iter()
        .take(8)
        .map(|(body, count)| format!("{count}x {body}"))
        .collect::<Vec<_>>()
        .join(" | ");
    Some(format!("xml fast path script misses: {top}"))
}
