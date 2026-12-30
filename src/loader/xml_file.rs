//! XML file loading and element processing.

use crate::lua_api::LoaderEnv;
use crate::lua_api::globals::security::{mark_secure_state, secure_replay_env_table};
use crate::lua_api::methods::{table_get_static, table_set_static};
use crate::lua_api::script_helpers::{CallerTaint, call_error_handler_state};
use crate::widget::ForbiddenCreation;
use crate::xml::{
    FrameXml, XmlDiagnosticContext, XmlElement, dynamic_intrinsics_by_top_level,
    parse_xml_file_with_source, top_level_element_tags, validate_xml_warnings,
};
use rilua::vm::table::Table;
use rilua::{Function, LuaApiMut, Val};
use std::path::Path;
use std::time::Instant;

use super::LoadTiming;
use super::addon::AddonContext;
use super::error::LoadError;
use super::file_diagnostics::{
    is_recorded_xml_failure, record_file_diagnostic, uses_wrath_file_diagnostics,
};
use super::helpers::resolve_xml_path_with_virtual;
use super::lua_file::load_lua_file_named;
use super::xml_color::{lua_channels, lua_color_name};
use super::xml_frame::create_frame_from_xml;

/// Load an XML file, processing its elements.
/// Returns the number of Lua files loaded from Script elements.
pub fn load_xml_file(
    env: &LoaderEnv<'_>,
    path: &Path,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
    warnings: &mut Vec<String>,
) -> Result<usize, LoadError> {
    let relative = path.strip_prefix(ctx.addon_root).unwrap_or(path);
    let declared_path =
        sim_addon_source::xml_file_chunk_name(ctx.name, &relative.to_string_lossy());
    load_xml_file_declared(env, path, &declared_path, ctx, timing, warnings)
}

pub(crate) fn load_xml_file_declared(
    env: &LoaderEnv<'_>,
    path: &Path,
    declared_path: &str,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
    warnings: &mut Vec<String>,
) -> Result<usize, LoadError> {
    let _xml_load_addon_guard = super::enter_xml_load_addon_context(env);
    let xml_start = Instant::now();
    let (xml_source, mut ui) = parse_xml_with_diagnostics(env, path, ctx, warnings)?;
    timing.xml_parse_time += xml_start.elapsed();
    let xml_dir = path.parent().unwrap_or(Path::new("."));
    let xml_name = sim_addon_source::addon_virtual_path(path, ctx.addon_root, ctx.name)
        .unwrap_or_else(|| path.display().to_string().replace('\\', "/"));
    let raw_tags = annotate_xml_diagnostics(env, &xml_source, &xml_name, &mut ui.elements);
    load_xml_elements(
        env,
        &ui.elements,
        &raw_tags,
        xml_dir,
        declared_path,
        ctx,
        timing,
        warnings,
    )
}

fn parse_xml_with_diagnostics(
    env: &LoaderEnv<'_>,
    path: &Path,
    ctx: &AddonContext<'_>,
    warnings: &mut Vec<String>,
) -> Result<(String, crate::xml::UiXml), LoadError> {
    parse_xml_file_with_source(path).map_err(|error| {
        if uses_wrath_file_diagnostics() {
            let message = match &error {
                crate::xml::XmlLoadError::Parse(_) => "Couldn't parse XML in",
                crate::xml::XmlLoadError::Io(_) | crate::xml::XmlLoadError::IoWithPath { .. } => {
                    "Couldn't open"
                }
            };
            record_file_diagnostic(warnings, ctx, path, message);
        } else {
            report_xml_error(env, &error.to_string());
        }
        LoadError::Xml(error)
    })
}

fn annotate_xml_diagnostics(
    env: &LoaderEnv<'_>,
    source: &str,
    xml_name: &str,
    elements: &mut [XmlElement],
) -> Vec<String> {
    let mut sim = env.state().borrow_mut();
    let context = XmlDiagnosticContext {
        file_name: Some(xml_name),
        source_location: sim.cvars.get_bool("enableSourceLocationLookup"),
    };
    let messages = validate_xml_warnings(source, &mut sim.xml_intrinsics, context, elements);
    let dynamic_lists = dynamic_intrinsics_by_top_level(source, &sim.xml_intrinsics);
    for message in messages {
        sim.queue_operation_warning(message);
    }
    for (element, list) in elements.iter_mut().zip(dynamic_lists) {
        if let Some((frame, _)) = element.as_frame_data_mut() {
            frame.dynamic_intrinsic_warnings.extend(list);
        }
    }
    top_level_element_tags(source)
}

fn load_xml_elements(
    env: &LoaderEnv<'_>,
    elements: &[XmlElement],
    raw_tags: &[String],
    xml_dir: &Path,
    declared_path: &str,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
    warnings: &mut Vec<String>,
) -> Result<usize, LoadError> {
    let mut lua_count = 0;
    let mut first_include_error = None;
    for (index, element) in elements.iter().enumerate() {
        if process_dynamic_intrinsic_element(env, element, raw_tags.get(index)) {
            continue;
        }
        let outcome =
            load_timed_element(env, element, xml_dir, declared_path, ctx, timing, warnings);
        lua_count += settle_xml_element(env, element, outcome, &mut first_include_error)?;
    }
    first_include_error.map_or(Ok(lua_count), Err)
}

fn settle_xml_element(
    env: &LoaderEnv<'_>,
    element: &XmlElement,
    outcome: Result<usize, LoadError>,
    first_include_error: &mut Option<LoadError>,
) -> Result<usize, LoadError> {
    let Err(error) = outcome else { return outcome };
    if uses_wrath_file_diagnostics()
        && matches!(
            element,
            XmlElement::Include(_) | XmlElement::IncludeLower(_)
        )
    {
        // Finish the siblings, then return the already-reported child failure.
        first_include_error.get_or_insert(error);
        return Ok(0);
    }
    if !matches!(error, LoadError::Lua(_)) && !is_recorded_xml_failure(&error) {
        report_xml_error(env, &error.to_string());
    }
    Err(error)
}

fn process_dynamic_intrinsic_element(
    env: &LoaderEnv<'_>,
    element: &XmlElement,
    raw_tag: Option<&String>,
) -> bool {
    if !matches!(element, XmlElement::Unknown) {
        return false;
    }
    let Some(raw_tag) = raw_tag else {
        return false;
    };
    let lower = raw_tag.to_ascii_lowercase();
    let intrinsic = env.state().borrow().xml_intrinsics.get(&lower).cloned();
    let Some(intrinsic) = intrinsic else {
        return false;
    };
    if intrinsic.nested {
        env.state()
            .borrow_mut()
            .queue_operation_warning(format!("Unknown frame type: {}", intrinsic.display_name));
    }
    true
}

/// Attribute only time not already counted in another timing bucket (Lua
/// compile/exec, I/O, nested XML) to `xml_process_time`.
fn load_timed_element(
    env: &LoaderEnv<'_>,
    element: &XmlElement,
    xml_dir: &Path,
    declared_path: &str,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
    warnings: &mut Vec<String>,
) -> Result<usize, LoadError> {
    let counted_before = timing.independently_counted_time();
    let process_start = Instant::now();
    let result = process_completed_top_level_element(
        env,
        element,
        xml_dir,
        declared_path,
        ctx,
        timing,
        warnings,
    );
    let counted_child_time = timing
        .independently_counted_time()
        .saturating_sub(counted_before);
    timing.xml_process_time += process_start.elapsed().saturating_sub(counted_child_time);
    result
}

/// Only the document-level loop owns this presentation boundary. ScopedModifier
/// recursion and nested frame construction continue through process_element.
fn process_completed_top_level_element(
    env: &LoaderEnv<'_>,
    element: &XmlElement,
    xml_dir: &Path,
    declared_path: &str,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
    warnings: &mut Vec<String>,
) -> Result<usize, LoadError> {
    if resolve_frame_element(element).is_none() {
        return process_element(env, element, xml_dir, declared_path, ctx, timing, warnings);
    }
    let constructed = process_timed_frame(env, element, ctx, timing)?;
    if constructed {
        // The original Wrath error panel reads cursor geometry while FrameXML
        // still loads, before any update tick; nested LoadAddOn calls included.
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
            env.with_state(crate::lua_api::editbox_update::flush_state)
                .map_err(|error| LoadError::Lua(error.to_string()))?;
        }
        // Children, bindings and lifecycle handlers have returned to this host.
        // A nested LoadAddOn remains inside its caller's Lua execution.
        env.with_state(crate::lua_api::editbox_update::flush_state_at_host_boundary)
            .map_err(|error| LoadError::Lua(error.to_string()))?;
    }
    Ok(0)
}

/// Process a single top-level XML element.
/// Returns the number of Lua files loaded (0 or 1, or recursive count for includes).
fn process_element(
    env: &LoaderEnv<'_>,
    element: &XmlElement,
    xml_dir: &Path,
    declared_path: &str,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
    warnings: &mut Vec<String>,
) -> Result<usize, LoadError> {
    match element {
        XmlElement::Script(s) | XmlElement::ScriptLower(s) => {
            process_script(env, s, xml_dir, declared_path, ctx, timing, warnings)
        }
        XmlElement::Include(i) | XmlElement::IncludeLower(i) => {
            process_include(env, i, xml_dir, declared_path, ctx, timing, warnings)
        }
        XmlElement::ScopedModifier(scoped) => {
            process_scoped_modifier(env, scoped, xml_dir, declared_path, ctx, timing, warnings)
        }
        _ => apply_xml_declaration(env, element, ctx, timing).map(|()| 0),
    }
}

fn apply_xml_declaration(
    env: &LoaderEnv<'_>,
    element: &XmlElement,
    ctx: &AddonContext<'_>,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    if let Some(animation) = top_level_animation(element) {
        register_virtual_animation(animation);
        return Ok(());
    }
    match element {
        XmlElement::Font(font) => {
            create_font_object(env, font)?;
            register_virtual_font(font);
        }
        XmlElement::FontFamily(family) => {
            create_font_family_object(env, family)?;
        }
        XmlElement::Actor(actor) => register_virtual_actor(env, actor),
        XmlElement::Texture(texture) => register_virtual_texture(env, texture),
        XmlElement::FontString(text) => register_virtual_font_string(env, text),
        XmlElement::AnimationGroup(group) => register_virtual_anim_group(group),
        XmlElement::Binding(binding) => apply_xml_binding(env, binding, ctx)?,
        XmlElement::ModifiedClick(_) => (),
        _ => {
            process_timed_frame(env, element, ctx, timing)?;
        }
    }
    Ok(())
}

fn apply_xml_binding(
    env: &LoaderEnv<'_>,
    binding: &crate::xml::BindingXml,
    ctx: &AddonContext<'_>,
) -> Result<(), LoadError> {
    let Some(name) = &binding.name else {
        return Ok(());
    };
    mark_addon_has_bindings(env, ctx.name);
    if !env.state().borrow_mut().keybindings.declare_command(name) {
        env.state()
            .borrow_mut()
            .queue_operation_warning(duplicate_binding_warning(name, binding));
        return Ok(());
    }
    install_binding_body(env, binding, name, ctx)?;
    declare_binding_rows(env, binding, name);
    if let Some(key) = &binding.default {
        env.state()
            .borrow_mut()
            .keybindings
            .declare_default(key, name);
    }
    Ok(())
}

/// The text of the one `LUA_WARNING` argument. The client can put a location before it.
fn duplicate_binding_warning(name: &str, binding: &crate::xml::BindingXml) -> String {
    let source = binding
        .source_path
        .as_ref()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    format!("Binding {name} was attempted to be loaded more than once. Source: {source}")
}

fn install_binding_body(
    env: &LoaderEnv<'_>,
    binding: &crate::xml::BindingXml,
    name: &str,
    ctx: &AddonContext<'_>,
) -> Result<(), LoadError> {
    let (Some(body), Some(path)) = (&binding.body, &binding.source_path) else {
        return Ok(());
    };
    let body = body.trim_start();
    if body.is_empty() {
        return Ok(());
    }
    let source = format!(
        "{}{body}",
        "\n".repeat(binding.source_line.saturating_sub(1))
    );
    let chunk_name = format!("@{}", path.display());
    // INFERRED: a body runs in the global environment, also for a secure addon. The body of PINGATTACK
    // calls `PingUtil`, and Blizzard_PingUI loads that file with `[LoadIntoEnvironment global]`.
    let body_ctx = AddonContext {
        name: ctx.name,
        table: ctx.table,
        addon_root: ctx.addon_root,
        use_secure_env: false,
        taint: ctx.taint,
    };
    let function = compile_binding_body(env, &source, &chunk_name, &body_ctx)?;
    env.state().borrow_mut().keybindings.bodies.insert(
        name.to_string(),
        crate::lua_api::sim_substates::BindingBody {
            function,
            run_on_up: binding.run_on_up,
        },
    );
    Ok(())
}

/// Rows of the key binding panel, in XML order. A header row has the name `HEADER_<header>`
/// (Blizzard_BindingUI.lua:87). INFERRED: hidden and platform rows are not in the list.
fn declare_binding_rows(env: &LoaderEnv<'_>, binding: &crate::xml::BindingXml, name: &str) {
    if binding.hidden || binding.platform.is_some() {
        return;
    }
    env.state().borrow_mut().keybindings.declare_rows(
        name,
        binding.header.as_deref(),
        binding.category.as_deref(),
    );
}

fn mark_addon_has_bindings(env: &LoaderEnv<'_>, name: &str) {
    let mut state = env.state().borrow_mut();
    if let Some(addon) = state
        .addons
        .iter_mut()
        .find(|addon| addon.folder_name == name)
    {
        addon.contains_bindings = true;
    }
}

fn compile_binding_body(
    env: &LoaderEnv<'_>,
    source: &str,
    chunk_name: &str,
    ctx: &AddonContext<'_>,
) -> Result<Val, LoadError> {
    env.with_state(|state| {
        let function = LuaApiMut::load_bytes(state, source.as_bytes(), chunk_name)
            .map_err(|error| LoadError::Lua(error.to_string()))?;
        super::lua_file::prepare_addon_function(state, &function, ctx)?;
        let value = Val::Function(function.gc_ref());
        let roots =
            crate::lua_api::methods::registry_table_or_create(state, "__binding_body_roots");
        if let Val::Table(table_ref) = roots {
            let table = state
                .gc
                .tables
                .get_mut(table_ref)
                .ok_or_else(|| LoadError::Lua("binding root table unavailable".into()))?;
            table
                .raw_set(value, Val::Bool(true), &state.gc.string_arena)
                .map_err(|error| LoadError::Lua(error.to_string()))?;
            state.gc.barrier_back(table_ref);
        }
        Ok(value)
    })
}

fn process_timed_frame(
    env: &LoaderEnv<'_>,
    element: &XmlElement,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
) -> Result<bool, LoadError> {
    let frame_start = Instant::now();
    let constructed = process_frame_element(env, element, ctx, timing)?;
    timing.xml_frame_create_time += frame_start.elapsed();
    Ok(constructed)
}

fn top_level_animation(element: &XmlElement) -> Option<&crate::xml::AnimationXml> {
    match element {
        XmlElement::Animation(animation)
        | XmlElement::Alpha(animation)
        | XmlElement::Translation(animation)
        | XmlElement::LineTranslation(animation)
        | XmlElement::Rotation(animation)
        | XmlElement::Scale(animation)
        | XmlElement::LineScale(animation)
        | XmlElement::Path(animation)
        | XmlElement::FlipBook(animation)
        | XmlElement::VertexColor(animation)
        | XmlElement::TextureCoordTranslation(animation)
        | XmlElement::RadialProgress(animation) => Some(animation),
        _ => None,
    }
}

/// Process a ScopedModifier element, temporarily setting forbidden state.
fn process_scoped_modifier(
    env: &LoaderEnv<'_>,
    scoped: &crate::xml::ScopedModifierXml,
    xml_dir: &Path,
    declared_path: &str,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
    warnings: &mut Vec<String>,
) -> Result<usize, LoadError> {
    let (scoped_env, fallback_guard) = scoped_modifier_env(env, scoped, ctx)?;
    let saved_scope = enter_scoped_modifier(env, scoped, scoped_env);
    set_loading_forbidden_object_table_global(
        env,
        scoped.use_forbidden_object_table.unwrap_or(false),
    )?;
    let mut count = 0;
    let result = scoped_modifier_children(
        env,
        scoped,
        xml_dir,
        declared_path,
        ctx,
        timing,
        warnings,
        &mut count,
    );
    let restore_result = finish_scoped_modifier(env, saved_scope, fallback_guard);
    result.and(restore_result).map(|()| count)
}

fn finish_scoped_modifier(
    env: &LoaderEnv<'_>,
    saved_scope: SavedScopedModifier,
    fallback_guard: Option<ScopedScriptEnvFallbackGuard>,
) -> Result<(), LoadError> {
    let restore_forbidden_object_table = saved_scope.use_forbidden_object_table;
    restore_scoped_modifier(env, saved_scope);
    let restore_result =
        set_loading_forbidden_object_table_global(env, restore_forbidden_object_table);
    if let Some(guard) = fallback_guard {
        restore_scoped_script_env_fallback(env, guard);
    }
    restore_result
}

fn scoped_modifier_children(
    env: &LoaderEnv<'_>,
    scoped: &crate::xml::ScopedModifierXml,
    xml_dir: &Path,
    declared_path: &str,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
    warnings: &mut Vec<String>,
    count: &mut usize,
) -> Result<(), LoadError> {
    for child in &scoped.elements {
        *count += process_element(env, child, xml_dir, declared_path, ctx, timing, warnings)?;
    }
    Ok(())
}

struct SavedScopedModifier {
    forbidden: Option<ForbiddenCreation>,
    full_lockdown: bool,
    script_env: Option<Val>,
    add_to_secure_env: bool,
    hide_from_global_env: bool,
    use_forbidden_object_table: bool,
    allow_untainted_creation: bool,
}

fn enter_scoped_modifier(
    env: &LoaderEnv<'_>,
    scoped: &crate::xml::ScopedModifierXml,
    scoped_env: Option<Val>,
) -> SavedScopedModifier {
    let mut state = env.state().borrow_mut();
    let saved = SavedScopedModifier {
        forbidden: state.widgets.forbidden_creation,
        full_lockdown: state.loading_full_lockdown,
        script_env: state.loading_scoped_script_env,
        add_to_secure_env: state.loading_add_to_secure_env,
        hide_from_global_env: state.loading_hide_from_global_env,
        use_forbidden_object_table: state.loading_use_forbidden_object_table,
        allow_untainted_creation: state.loading_allow_untainted_creation,
    };
    if scoped.forbidden.unwrap_or(false) {
        state.widgets.forbidden_creation = Some(ForbiddenCreation::XmlScope);
    }
    if let Some(full_lockdown) = scoped.full_lockdown {
        state.loading_full_lockdown = full_lockdown;
    }
    if let Some(scoped_env) = scoped_env {
        state.loading_scoped_script_env = Some(scoped_env);
    }
    if scoped.add_to_secure_env.unwrap_or(false) {
        state.loading_add_to_secure_env = true;
    }
    if scoped.hide_from_global_env.unwrap_or(false) {
        state.loading_hide_from_global_env = true;
    }
    if scoped.use_forbidden_object_table.unwrap_or(false) {
        state.loading_use_forbidden_object_table = true;
        state.loading_allow_untainted_creation = scoped.allow_untainted_creation.unwrap_or(false);
    }
    saved
}

fn restore_scoped_modifier(env: &LoaderEnv<'_>, saved: SavedScopedModifier) {
    let mut state = env.state().borrow_mut();
    state.widgets.forbidden_creation = saved.forbidden;
    state.loading_full_lockdown = saved.full_lockdown;
    state.loading_scoped_script_env = saved.script_env;
    state.loading_add_to_secure_env = saved.add_to_secure_env;
    state.loading_hide_from_global_env = saved.hide_from_global_env;
    state.loading_use_forbidden_object_table = saved.use_forbidden_object_table;
    state.loading_allow_untainted_creation = saved.allow_untainted_creation;
}

fn set_loading_forbidden_object_table_global(
    env: &LoaderEnv<'_>,
    enabled: bool,
) -> Result<(), LoadError> {
    env.with_state(|state| {
        table_set_static(
            state,
            Val::Table(state.global),
            "__wowLoadingUseForbiddenObjectTable",
            if enabled { Val::Bool(true) } else { Val::Nil },
        );
        Ok::<(), crate::Error>(())
    })
    .map_err(|error| LoadError::Lua(error.to_string()))
}

type TableRef = rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>;

struct ScopedScriptEnvFallbackGuard {
    env_ref: TableRef,
    metatable_ref: TableRef,
    original_metatable: Option<TableRef>,
    fallback: Val,
}

fn scoped_modifier_env(
    env: &LoaderEnv<'_>,
    scoped: &crate::xml::ScopedModifierXml,
    ctx: &AddonContext,
) -> Result<(Option<Val>, Option<ScopedScriptEnvFallbackGuard>), LoadError> {
    if !scoped.scripts_use_given_env.unwrap_or(false) {
        return Ok((None, None));
    }
    let Val::Table(env_ref) = ctx.table else {
        return Err(LoadError::Lua(
            "ScopedModifier scriptsUseGivenEnv requires addon environment table".to_string(),
        ));
    };
    if is_retail_secure_addon(ctx) {
        return Ok((Some(ctx.table), None));
    }
    let (value, guard) = env
        .with_state(|state| {
            let fallback = scoped_script_fallback_env(state, ctx.use_secure_env)?;
            let guard = ensure_scoped_script_env_fallback(state, env_ref, fallback)?;
            Ok::<_, crate::Error>((Val::Table(env_ref), guard))
        })
        .map_err(|e| LoadError::Lua(e.to_string()))?;
    Ok((Some(value), guard))
}

fn restore_scoped_script_env_fallback(env: &LoaderEnv<'_>, guard: ScopedScriptEnvFallbackGuard) {
    let _ = env.with_state(|state| {
        restore_scoped_script_env_state(state, guard);
        Ok::<(), crate::Error>(())
    });
}

fn restore_scoped_script_env_state(
    state: &mut rilua::vm::state::LuaState,
    guard: ScopedScriptEnvFallbackGuard,
) {
    let current = state
        .gc
        .tables
        .get(guard.env_ref)
        .and_then(Table::metatable);
    if current != Some(guard.metatable_ref) {
        return;
    }
    let index_key = state.gc.intern_string_static(b"__index");
    if scoped_env_metatable_index(state, guard.metatable_ref, index_key) != guard.fallback {
        return;
    }
    clear_scoped_env_metatable_index(state, guard.metatable_ref, index_key);
    if guard.original_metatable.is_none()
        && scoped_env_metatable_is_empty(state, guard.metatable_ref)
    {
        detach_scoped_env_metatable(state, guard.env_ref);
    }
}

fn scoped_env_metatable_index(
    state: &rilua::vm::state::LuaState,
    metatable_ref: TableRef,
    index_key: rilua::vm::gc::arena::GcRef<rilua::vm::string::LuaString>,
) -> Val {
    state
        .gc
        .tables
        .get(metatable_ref)
        .map(|table| table.get_str(index_key, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

fn clear_scoped_env_metatable_index(
    state: &mut rilua::vm::state::LuaState,
    metatable_ref: TableRef,
    index_key: rilua::vm::gc::arena::GcRef<rilua::vm::string::LuaString>,
) {
    if let Some(metatable) = state.gc.tables.get_mut(metatable_ref) {
        let _ = metatable.raw_set(Val::Str(index_key), Val::Nil, &state.gc.string_arena);
    }
    state.gc.barrier_back(metatable_ref);
}

fn detach_scoped_env_metatable(state: &mut rilua::vm::state::LuaState, env_ref: TableRef) {
    if let Some(table) = state.gc.tables.get_mut(env_ref) {
        table.set_metatable(None);
    }
    state.gc.barrier_back(env_ref);
}

fn scoped_env_metatable_is_empty(
    state: &rilua::vm::state::LuaState,
    metatable_ref: TableRef,
) -> bool {
    state.gc.tables.get(metatable_ref).is_none_or(|table| {
        table.array_slice().iter().all(|value| value.is_nil())
            && table.hash_entries().iter().all(|(_, value)| value.is_nil())
    })
}

fn is_retail_secure_addon(ctx: &AddonContext<'_>) -> bool {
    ctx.use_secure_env && crate::client_profile::is_active_retail_12_1_5()
}

fn scoped_script_fallback_env(
    state: &mut rilua::vm::state::LuaState,
    use_secure_env: bool,
) -> crate::Result<Val> {
    if use_secure_env {
        return secure_replay_env_table(state)
            .map(Val::Table)
            .map_err(crate::Error::from);
    }
    Ok(Val::Table(state.global))
}

fn ensure_scoped_script_env_fallback(
    state: &mut rilua::vm::state::LuaState,
    env_ref: TableRef,
    fallback: Val,
) -> crate::Result<Option<ScopedScriptEnvFallbackGuard>> {
    let index_key = state.gc.intern_string_static(b"__index");
    let original_metatable = state.gc.tables.get(env_ref).and_then(Table::metatable);
    let metatable_ref = match original_metatable {
        Some(metatable_ref) => {
            if scoped_env_metatable_has_index(state, metatable_ref, index_key) {
                return Ok(None);
            }
            metatable_ref
        }
        None => attach_scoped_fallback_metatable(state, env_ref)?,
    };
    if let Some(metatable) = state.gc.tables.get_mut(metatable_ref) {
        let _ = metatable.raw_set(Val::Str(index_key), fallback, &state.gc.string_arena);
    }
    state.gc.barrier_back(metatable_ref);
    Ok(Some(ScopedScriptEnvFallbackGuard {
        env_ref,
        metatable_ref,
        original_metatable,
        fallback,
    }))
}

fn scoped_env_metatable_has_index(
    state: &rilua::vm::state::LuaState,
    metatable_ref: TableRef,
    index_key: rilua::vm::gc::arena::GcRef<rilua::vm::string::LuaString>,
) -> bool {
    state
        .gc
        .tables
        .get(metatable_ref)
        .is_some_and(|table| table.get_str(index_key, &state.gc.string_arena) != Val::Nil)
}

fn attach_scoped_fallback_metatable(
    state: &mut rilua::vm::state::LuaState,
    env_ref: TableRef,
) -> crate::Result<TableRef> {
    let metatable = crate::lua_api::methods::create_table(state);
    let Val::Table(metatable_ref) = metatable else {
        unreachable!("create_table must return table");
    };
    if let Some(table) = state.gc.tables.get_mut(env_ref) {
        table.set_metatable(Some(metatable_ref));
    }
    state.gc.barrier_back(env_ref);
    Ok(metatable_ref)
}

/// Process a Script element (file reference or inline code).
fn process_script(
    env: &LoaderEnv<'_>,
    s: &crate::xml::ScriptXml,
    xml_dir: &Path,
    declared_path: &str,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
    warnings: &mut Vec<String>,
) -> Result<usize, LoadError> {
    let file_count = if let Some(file) = &s.file {
        let Some(file) = env.toc_cache().locale.selected_file_path(file) else {
            return Ok(0);
        };
        load_xml_script_reference(env, file, xml_dir, declared_path, ctx, timing, warnings)?
    } else {
        0
    };
    let Some(inline) = &s.inline else {
        return Ok(file_count);
    };
    let chunk_name = format!("{declared_path}:<Scripts>");
    run_inline_script(env, ctx, inline, &chunk_name, timing)?;
    Ok(file_count + 1)
}

fn load_xml_script_reference(
    env: &LoaderEnv<'_>,
    file: &str,
    xml_dir: &Path,
    declared_path: &str,
    ctx: &AddonContext<'_>,
    timing: &mut LoadTiming,
    warnings: &mut Vec<String>,
) -> Result<usize, LoadError> {
    let (script_path, virtual_path) = resolve_xml_child(ctx, xml_dir, declared_path, file);
    let chunk_name = format!("@{virtual_path}");
    let result =
        load_xml_lua_file(env, &script_path, &chunk_name, ctx, timing, warnings).map(|_| 1);
    if uses_wrath_file_diagnostics() {
        return continue_wrath_parent_after_child(file, result);
    }
    match result {
        Err(LoadError::Lua(_)) => Ok(1),
        result => result,
    }
}

fn run_inline_script(
    env: &LoaderEnv<'_>,
    ctx: &AddonContext,
    inline: &str,
    chunk_name: &str,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    let func = match compile_inline_script(env, inline, chunk_name, timing) {
        Ok(func) => func,
        Err(LoadError::Lua(_)) => return Ok(()),
        Err(error) => return Err(error),
    };
    let call_start = Instant::now();
    mark_inline_script_secure(env, ctx, &func)?;
    apply_inline_script_scope(env, ctx, &func)?;
    call_inline_script(env, ctx, &func)?;
    record_inline_script_call_timing(timing, call_start);
    Ok(())
}

fn apply_inline_script_scope(
    env: &LoaderEnv<'_>,
    ctx: &AddonContext<'_>,
    func: &Function,
) -> Result<(), LoadError> {
    env.with_state(|state| {
        let result = (|| {
            if uses_retail_secure_scoped_inline_env(state, ctx)? {
                let secure_ref = crate::lua_api::globals::security::secure_env_table(state)
                    .map_err(|error| LoadError::Lua(error.to_string()))?;
                let secure_env = rilua::Table::from_gc_ref(secure_ref);
                rilua::api::state_set_fenv(state, func, &secure_env)
                    .map_err(|error| LoadError::Lua(error.to_string()))
            } else {
                crate::lua_api::loader_env::apply_loading_scoped_fenv_state(state, func)
                    .map_err(|error| LoadError::Lua(error.to_string()))
            }
        })();
        result.map_err(|error| {
            call_error_handler_state(state, &error.to_string());
            error
        })
    })
}

fn uses_retail_secure_scoped_inline_env(
    state: &mut rilua::vm::state::LuaState,
    ctx: &AddonContext<'_>,
) -> Result<bool, LoadError> {
    if !is_retail_secure_addon(ctx) {
        return Ok(false);
    }
    crate::lua_api::methods::borrow_state(state)
        .map(|sim| sim.loading_scoped_script_env.is_some())
        .map_err(|error| LoadError::Lua(error.to_string()))
}

fn compile_inline_script(
    env: &LoaderEnv<'_>,
    inline: &str,
    chunk_name: &str,
    timing: &mut LoadTiming,
) -> Result<Function, LoadError> {
    let source = inline.trim_start();
    let compile_start = Instant::now();
    let profile_start = crate::loader::chunk_cache::start_generated_chunk_profile();
    let func_result =
        env.with_state(|state| LuaApiMut::load_bytes(state, source.as_bytes(), chunk_name));
    let compile_elapsed = compile_start.elapsed();
    crate::loader::chunk_cache::profile_generated_chunk(
        profile_start,
        chunk_name,
        crate::loader::bytecode_cache::content_hash(source.as_bytes(), chunk_name),
        source.len(),
        "compile",
    );
    timing.lua_compile_time += compile_elapsed;
    timing.lua_exec_time += compile_elapsed;

    func_result.map_err(|error| report_inline_compile_error(env, error))
}

fn report_inline_compile_error(env: &LoaderEnv<'_>, error: rilua::LuaError) -> LoadError {
    let message = crate::lua_errors::format_lua_error(error);
    let _ = env.with_state(|state| {
        // Unlike file and frame-handler syntax errors, this has no deferred Lua warning.
        call_error_handler_state(state, &message);
        Ok::<(), crate::Error>(())
    });
    LoadError::Lua(message)
}

fn mark_inline_script_secure(
    env: &LoaderEnv<'_>,
    ctx: &AddonContext,
    func: &Function,
) -> Result<(), LoadError> {
    if !ctx.use_secure_env {
        return Ok(());
    }

    env.with_state(|state| {
        mark_secure_state(state, func).map_err(|e| {
            call_error_handler_state(state, &e.to_string());
            LoadError::Lua(e.to_string())
        })
    })
}

fn call_inline_script(
    env: &LoaderEnv<'_>,
    ctx: &AddonContext,
    func: &Function,
) -> Result<(), LoadError> {
    // In WoW, runtime errors in inline <Script> elements are caught by the
    // error handler and don't abort XML file processing.
    env.with_state(|state| {
        let caller = CallerTaint::capture(state);
        if let Err(e) = super::lua_file::exec_addon_func(state, caller, func, ctx, None) {
            tracing::warn!("Inline script error: {}", e);
        }
        Ok::<(), LoadError>(())
    })
}

fn record_inline_script_call_timing(timing: &mut LoadTiming, call_start: Instant) {
    let call_elapsed = call_start.elapsed();
    timing.lua_call_time += call_elapsed;
    timing.lua_exec_time += call_elapsed;
}

fn report_xml_error(env: &LoaderEnv<'_>, error: &str) {
    let _ = env.with_state(|state| {
        call_error_handler_state(state, error);
        Ok::<(), crate::Error>(())
    });
}

/// Process an Include element (XML or Lua file).
fn process_include(
    env: &LoaderEnv<'_>,
    i: &crate::xml::IncludeXml,
    xml_dir: &Path,
    declared_path: &str,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
    warnings: &mut Vec<String>,
) -> Result<usize, LoadError> {
    let Some(file) = env.toc_cache().locale.selected_file_path(&i.file) else {
        return Ok(0);
    };
    let (include_path, virtual_path) = resolve_xml_child(ctx, xml_dir, declared_path, file);
    if file.ends_with(".lua") {
        // In WoW, Lua errors in <Script file="..."> includes are caught and don't
        // abort XML file processing — same as inline <Script> elements.
        let chunk_name = format!("@{virtual_path}");
        if let Err(e) = load_xml_lua_file(env, &include_path, &chunk_name, ctx, timing, warnings) {
            tracing::warn!("Script file include error ({}): {}", i.file, e);
        }
        Ok(1)
    } else {
        load_xml_file_declared(env, &include_path, &virtual_path, ctx, timing, warnings)
    }
}

fn resolve_xml_child(
    ctx: &AddonContext<'_>,
    xml_dir: &Path,
    declared_path: &str,
    child: &str,
) -> (std::path::PathBuf, String) {
    let parent = declared_path.rsplit_once('/').map_or("", |(dir, _)| dir);
    let addon_root = format!("Interface/AddOns/{}", ctx.name);
    resolve_xml_path_with_virtual(xml_dir, ctx.addon_root, parent, &addon_root, child)
}

fn continue_wrath_parent_after_child(
    file: &str,
    result: Result<usize, LoadError>,
) -> Result<usize, LoadError> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        return result;
    }
    match result {
        Ok(count) => Ok(count),
        Err(error) => {
            tracing::warn!("Included file error ({}): {}", file, error);
            Ok(0)
        }
    }
}

fn load_xml_lua_file(
    env: &LoaderEnv<'_>,
    path: &Path,
    chunk_name: &str,
    ctx: &AddonContext<'_>,
    timing: &mut LoadTiming,
    warnings: &mut Vec<String>,
) -> Result<(), LoadError> {
    let result = load_lua_file_named(env, path, chunk_name, ctx, timing);
    if uses_wrath_file_diagnostics() && matches!(&result, Err(LoadError::IoWithPath { .. })) {
        record_file_diagnostic(warnings, ctx, path, "Error loading");
    }
    result
}

/// Extract the FrameXml data, widget type, and optional intrinsic name from an XmlElement.
///
/// XmlElement-specific overrides vs the shared `widget_type_for_tag`:
/// - `DropDownToggleButton` and `EventButton` map to plain `"Button"` (no intrinsic)
fn resolve_frame_element(
    element: &XmlElement,
) -> Option<(&FrameXml, &'static str, Option<&'static str>)> {
    let (f, tag) = element.as_frame_data()?;
    let (wt, intrinsic) = match tag {
        "DropDownToggleButton" | "EventButton" => ("Button", None),
        _ => crate::xml::widget_type_for_tag(tag)?,
    };
    let intrinsic = intrinsic.or_else(|| super::xml_frame::registered_intrinsic_tag(tag));
    Some((f, wt, intrinsic))
}

fn register_virtual_actor(env: &LoaderEnv<'_>, actor: &crate::xml::ActorXml) {
    if actor.is_virtual == Some(true)
        && let Some(name) = actor.name.as_deref()
    {
        let mut registered = actor.clone();
        registered.declaration_taint = super::xml_frame::current_loading_template_taint(env);
        crate::xml::register_actor_template(name, registered);
    }
}

/// Register a virtual Texture template (e.g. TextStatusBarSparkTemplate).
pub(super) fn register_virtual_texture(env: &LoaderEnv<'_>, texture: &crate::xml::TextureXml) {
    if texture.is_virtual == Some(true)
        && let Some(ref name) = texture.name
    {
        let mut registered = texture.clone();
        registered.declaration_taint = super::xml_frame::current_loading_template_taint(env);
        crate::xml::register_texture_template(name, registered);
    }
}

/// Register a virtual FontString template (e.g.
/// `UserScaledFontStringTemplate`). FontString templates live in their
/// own registry — see `src/xml/template.rs::register_font_string_template`.
pub(super) fn register_virtual_font_string(
    env: &LoaderEnv<'_>,
    fontstring: &crate::xml::FontStringXml,
) {
    if fontstring.is_virtual == Some(true)
        && let Some(ref name) = fontstring.name
    {
        let mut registered = fontstring.clone();
        registered.declaration_taint = super::xml_frame::current_loading_template_taint(env);
        crate::xml::register_font_string_template(name, registered);
    }
}

fn register_virtual_font(font: &crate::xml::FontXml) {
    if font.is_virtual == Some(true)
        && let Some(name) = font.name.as_deref().filter(|name| !name.is_empty())
    {
        crate::xml::register_animation_factory_font(name);
    }
}

fn register_virtual_animation(animation: &crate::xml::AnimationXml) {
    if animation.is_virtual == Some(true)
        && let Some(name) = &animation.name
    {
        crate::xml::register_animation_template(name, animation.clone());
    }
}

/// Register a top-level virtual AnimationGroup template.
fn register_virtual_anim_group(anim_group: &crate::xml::AnimationGroupXml) {
    if anim_group.is_virtual == Some(true)
        && let Some(ref name) = anim_group.name
    {
        crate::xml::register_anim_group_template(name, anim_group.clone());
    }
}

/// Process a frame-type XML element by dispatching to create_frame_from_xml.
fn process_frame_element(
    env: &LoaderEnv<'_>,
    element: &XmlElement,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
) -> Result<bool, LoadError> {
    let Some((frame_xml, widget_type, intrinsic)) = resolve_frame_element(element) else {
        return Ok(false);
    };

    let _addon_table_guard = LoadingAddonContextGuard::install(env, ctx.table);
    let mut create =
        || create_frame_from_xml(env, frame_xml, widget_type, None, None, intrinsic, timing);
    // INFERRED (request 80, Q6b): the client loads an addon's files under its name.
    let created = match super::xml_frame::current_loading_template_taint(env) {
        Some(addon) => super::stack_taint::with_loader_source(env, Some(&addon), create),
        None => create(),
    }?;
    Ok(created.is_some())
}

struct LoadingAddonContextGuard<'env, 'lua> {
    env: &'env LoaderEnv<'lua>,
    previous: Val,
    previous_secure_env: Val,
}

impl<'env, 'lua> LoadingAddonContextGuard<'env, 'lua> {
    fn install(env: &'env LoaderEnv<'lua>, addon_table: Val) -> Self {
        let secure_env = env.state().borrow().loading_addon_secure_env == Some(true);
        let (previous, previous_secure_env) =
            set_loading_addon_context(env, addon_table, Val::Bool(secure_env))
                .unwrap_or((Val::Nil, Val::Nil));
        Self {
            env,
            previous,
            previous_secure_env,
        }
    }
}

impl Drop for LoadingAddonContextGuard<'_, '_> {
    fn drop(&mut self) {
        let _ = set_loading_addon_context(self.env, self.previous, self.previous_secure_env);
    }
}

fn set_loading_addon_context(
    env: &LoaderEnv<'_>,
    addon_table: Val,
    secure_env: Val,
) -> Result<(Val, Val), crate::Error> {
    env.with_state(|state| {
        let globals = Val::Table(state.global);
        let previous_table = table_get_static(state, globals, "__wow_loading_addon_table");
        let previous_secure_env =
            table_get_static(state, globals, "__wow_loading_addon_secure_env");
        table_set_static(state, globals, "__wow_loading_addon_table", addon_table);
        table_set_static(state, globals, "__wow_loading_addon_secure_env", secure_env);
        Ok((previous_table, previous_secure_env))
    })
}

/// Lua template for Font objects. Placeholders: {name}, {font_path}, {font_height},
/// {font_outline}, {justify_h}, {justify_v}.
const FONT_LUA_TEMPLATE: &str = r#"
{name} = CreateFont("{name}")
{name}:SetFont("{font_path}", {font_height}, "{font_outline}")
{name}:SetJustifyH("{justify_h}")
{name}:SetJustifyV("{justify_v}")
{name}.__font = "{font_path}"
{name}.__height = {font_height}
{name}.__outline = "{font_outline}"
{name}.__r = 1.0; {name}.__g = 1.0; {name}.__b = 1.0
"#;

/// Create a Font object in Lua from XML definition.
///
/// When `inherits` is set, copies properties from the parent font first,
/// then overrides with any explicitly specified attributes.
fn create_font_object(env: &LoaderEnv<'_>, font: &crate::xml::FontXml) -> Result<(), LoadError> {
    let Some(name) = &font.name else {
        return Ok(());
    };
    if name.is_empty() {
        return Ok(());
    }

    let font_path = font_path(font);
    let mut lua_code = build_font_lua_code(name, font, &font_path);
    lua_code.push_str(&font_style_override_lines(name, font));
    env.exec(&lua_code)
        .map_err(|e| LoadError::Lua(format!("Failed to create font {}: {}", name, e)))?;

    // Apply inheritance: copy properties from parent, then re-apply explicit overrides.
    if let Some(parent) = &font.inherits {
        let copy_code = build_font_inheritance_code(name, parent, font, &font_path);
        let _ = env.exec(&copy_code);
    }

    Ok(())
}

fn font_path(font: &crate::xml::FontXml) -> String {
    font.font
        .as_deref()
        .unwrap_or("Fonts/FRIZQT__.TTF")
        .replace('\\', "/")
}

fn build_font_lua_code(name: &str, font: &crate::xml::FontXml, font_path: &str) -> String {
    FONT_LUA_TEMPLATE
        .replace("{name}", name)
        .replace("{font_path}", font_path)
        .replace(
            "{font_height}",
            &font.xml_height().unwrap_or(12.0).to_string(),
        )
        .replace("{font_outline}", &font.xml_font_flags().unwrap_or_default())
        .replace("{justify_h}", font.justify_h.as_deref().unwrap_or("CENTER"))
        .replace("{justify_v}", font.justify_v.as_deref().unwrap_or("MIDDLE"))
}

fn build_font_inheritance_code(
    name: &str,
    parent: &str,
    font: &crate::xml::FontXml,
    font_path: &str,
) -> String {
    let mut copy_code = format!("if {parent} then {name}:CopyFontObject({parent}) end\n");
    append_font_override_lines(&mut copy_code, name, font, font_path);
    copy_code
}

/// Lua statements applying a `<Shadow>` element to the font object or font
/// string `name`.
pub(super) fn shadow_override_lines(name: &str, shadow: &crate::xml::ShadowXml) -> String {
    let (x, y) = shadow.stored_offset();
    let color = shadow.color.as_ref();
    let color = if let Some(named) = color.and_then(lua_color_name) {
        format!(
            "do local c = _G[\"{named}\"]; if c and c.GetRGBA then {name}:SetShadowColor(c:GetRGBA()) end end\n"
        )
    } else {
        let channels = color.map_or_else(
            || "0, 0, 0, 1".to_string(),
            |color| lua_channels(color, 0.0).join(", "),
        );
        format!("{name}:SetShadowColor({channels})\n")
    };
    format!("{name}:SetShadowOffset({x}, {y})\n{color}")
}

/// Lua statements applying a font's `<Color>` element to font object `name`,
/// the same two forms as the shadow colour.
fn text_color_override_lines(name: &str, color: &crate::xml::ColorXml) -> String {
    if let Some(named) = lua_color_name(color) {
        format!(
            "do local c = _G[\"{named}\"]; if c and c.GetRGBA then {name}:SetTextColor(c:GetRGBA()) elseif type(c) == 'table' then {name}:SetTextColor(c.r or 0, c.g or 0, c.b or 0, c.a or 1) end end\n{name}.__wow_named_color = \"{named}\"\n"
        )
    } else {
        format!(
            "{name}:SetTextColor({})\n",
            lua_channels(color, 1.0).join(", ")
        )
    }
}

fn append_font_override_lines(
    copy_code: &mut String,
    name: &str,
    font: &crate::xml::FontXml,
    font_path: &str,
) {
    // Re-apply explicit overrides from the XML so they win over inherited values.
    if font.font.is_some() {
        copy_code.push_str(&format!("{name}.__font = \"{font_path}\"\n"));
        copy_code.push_str(&format!("{name}.__fontPath = \"{font_path}\"\n"));
    }
    if let Some(h) = font.xml_height() {
        copy_code.push_str(&format!("{name}.__height = {h}\n"));
        copy_code.push_str(&format!("{name}.__fontHeight = {h}\n"));
    }
    if let Some(flags) = font.xml_font_flags() {
        copy_code.push_str(&format!("{name}.__outline = \"{flags}\"\n"));
        copy_code.push_str(&format!("{name}.__fontFlags = \"{flags}\"\n"));
    }
    if let Some(jh) = &font.justify_h {
        copy_code.push_str(&format!("{name}:SetJustifyH(\"{jh}\")\n"));
    }
    if let Some(jv) = &font.justify_v {
        copy_code.push_str(&format!("{name}:SetJustifyV(\"{jv}\")\n"));
    }
    copy_code.push_str(&font_style_override_lines(name, font));
}

/// Lua statements applying the spacing, `<Shadow>` and `<Color>` of `font` to
/// font object `name`.
fn font_style_override_lines(name: &str, font: &crate::xml::FontXml) -> String {
    let mut code = String::new();
    if let Some(spacing) = font.spacing {
        code.push_str(&format!("{name}:SetSpacing({spacing})\n"));
    }
    if let Some(shadow) = &font.shadow {
        code.push_str(&shadow_override_lines(name, shadow));
    }
    if let Some(color) = &font.color {
        code.push_str(&text_color_override_lines(name, color));
    }
    code
}

/// Create a FontFamily object in Lua from XML definition.
const FONT_FAMILY_LUA_TEMPLATE: &str = r#"
{name} = CreateFont("{name}")
{name}:SetFont("Fonts/FRIZQT__.TTF", 12.0, "")
{name}:SetTextColor(1.0, 1.0, 1.0)
{name}:SetJustifyH("CENTER")
{name}:SetJustifyV("MIDDLE")
{name}.__font = "Fonts/FRIZQT__.TTF"
{name}.__height = 12.0
{name}.__outline = ""
{name}.__r = 1.0; {name}.__g = 1.0; {name}.__b = 1.0
"#;

fn create_font_family_object(
    env: &LoaderEnv<'_>,
    font_family: &crate::xml::FontFamilyXml,
) -> Result<(), LoadError> {
    let Some(name) = &font_family.name else {
        return Ok(());
    };
    if name.is_empty() {
        return Ok(());
    }
    let lua_code = FONT_FAMILY_LUA_TEMPLATE.replace("{name}", name);
    env.exec(&lua_code)
        .map_err(|e| LoadError::Lua(format!("Failed to create font family {}: {}", name, e)))?;

    let overrides = build_roman_font_overrides(name, font_family);
    if !overrides.is_empty() {
        let _ = env.exec(&overrides);
    }
    Ok(())
}

/// Build Lua override statements from the roman member's font properties.
fn build_roman_font_overrides(name: &str, font_family: &crate::xml::FontFamilyXml) -> String {
    let font = match find_roman_font(font_family) {
        Some(f) => f,
        None => return String::new(),
    };
    let mut code = String::new();
    if let Some(path) = &font.font {
        let p = path.replace('\\', "/");
        code.push_str(&format!("{name}.__font = \"{p}\"\n"));
        code.push_str(&format!("{name}.__fontPath = \"{p}\"\n"));
    }
    if let Some(h) = font.xml_height() {
        code.push_str(&format!("{name}.__height = {h}\n"));
        code.push_str(&format!("{name}.__fontHeight = {h}\n"));
    }
    if let Some(flags) = font.xml_font_flags() {
        code.push_str(&format!("{name}.__outline = \"{flags}\"\n"));
        code.push_str(&format!("{name}.__fontFlags = \"{flags}\"\n"));
    }
    code.push_str(&font_style_override_lines(name, font));
    code
}

/// Find the roman alphabet member's font definition.
fn find_roman_font(font_family: &crate::xml::FontFamilyXml) -> Option<&crate::xml::FontXml> {
    font_family
        .members
        .iter()
        .find(|m| m.alphabet.as_deref() == Some("roman"))
        .and_then(|m| m.font.as_ref())
}

#[cfg(test)]
#[path = "xml_file_tests.rs"]
mod tests;
