//! rilua RustFn equivalents for global functions from create_frame.rs,
//! global_frames.rs, and dropdown_api.rs.
//!
//! Each public function is a `rilua::RustFn` compatible signature:
//!   `fn foo(state: &mut LuaState) -> LuaResult<u32>`
//! Args start at index 1 (no self).
//!
//! `register_all` registers all globals on a rilua Lua state.

mod client_types;
mod dropdown_api;
mod dropdown_children;
mod helpers;
pub mod helpers_shared;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod options;
mod simple_window;
mod template_chain;
mod template_scope;
mod template_use;

pub(crate) use client_types::log_uncreatable_xml_type;
pub(crate) use helpers::{
    append_parent_array_entry, apply_frame_mixin, apply_frame_mixins, resolve_xml_global,
};
pub(crate) use helpers_shared::{
    create_frame_instance, expand_parent_name, mark_frame_uses_forbidden_object_table,
    naming_parent, replace_parent_prefix,
};
pub(crate) use template_use::TemplateUse;

use crate::lua_api::globals::real::source_location::with_caller_position;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_id, frame_ref, val_to_string,
};
use crate::lua_bridge::FromStack;
use crate::lua_bridge::stack_val;
use crate::widget::WidgetType;
use helpers::set_global_raw;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

// ---------------------------------------------------------------------------
// CreateFrame
// ---------------------------------------------------------------------------

pub fn create_frame(state: &mut LuaState) -> LuaResult<u32> {
    let args = parse_create_frame_args(state, false)?;
    create_frame_from_args(state, args)
}

/// The same function as `CreateFrame` with one flag; its error texts say `CreateFrame` too.
/// VERIFIED (clean-room answer 435). See docs/specs/set-forbidden-restriction.md.
fn create_forbidden_frame(state: &mut LuaState) -> LuaResult<u32> {
    let args = parse_create_frame_args(state, true)?;
    create_frame_from_args(state, args)
}

fn create_frame_from_args(state: &mut LuaState, args: CreateFrameArgs) -> LuaResult<u32> {
    let is_xml_creation = borrow_state(state)?.suppress_runtime_on_load_depth > 0;
    if !is_xml_creation {
        crate::lua_api::warnings::begin_warning_operation_state(state)?;
    }
    let previous_defer = limit_deferral_to_xml_creation(state, is_xml_creation)?;
    let result = create_frame_from_args_inner(state, args);
    let finish_result = if !is_xml_creation {
        crate::lua_api::warnings::finish_warning_operation_state(state)
    } else {
        Ok(())
    };
    let restore_result = restore_xml_creation_deferral(state, previous_defer);
    finish_result?;
    restore_result?;
    result
}

fn limit_deferral_to_xml_creation(
    state: &mut LuaState,
    is_xml_creation: bool,
) -> LuaResult<Option<bool>> {
    if is_xml_creation {
        return Ok(None);
    }
    let mut sim = borrow_state_mut(state)?;
    Ok(Some(std::mem::replace(
        &mut sim.defer_xml_frame_anchors,
        false,
    )))
}

fn restore_xml_creation_deferral(state: &mut LuaState, previous: Option<bool>) -> LuaResult<()> {
    let Some(previous) = previous else {
        return Ok(());
    };
    let mut sim = borrow_state_mut(state)?;
    sim.defer_xml_frame_anchors = previous;
    Ok(())
}

fn create_frame_from_args_inner(state: &mut LuaState, mut args: CreateFrameArgs) -> LuaResult<u32> {
    ensure_untainted_creation_allowed(state, &args.frame_type)?;
    let fire_on_load = borrow_state(state)?.suppress_runtime_on_load_depth == 0;
    let scope = template_scope::requested_scope(state, &mut args, fire_on_load)?;
    let (parent_id, parent_explicit) = resolve_parent_id(state, args.parent_val)?;
    #[cfg(feature = "forbidden-aspects")]
    let parent_val = args.parent_val;
    let runtime_inherits = build_runtime_inherits(&args.frame_type, args.inherits.as_deref());
    let runtime_inherits =
        template_use::list_without_templates_in_use(state, runtime_inherits.as_deref())?
            .or(runtime_inherits);
    args.name = resolve_frame_name(state, args.name.take(), parent_id, parent_explicit)?;
    let forbidden = args.forbidden || scope.forbidden;
    let frame_id = template_scope::with_forbidden_creation(state, forbidden, |state| {
        let frame_id = register_runtime_frame(state, &args, parent_id, parent_explicit)?;
        if fire_on_load {
            record_creation_site(state, frame_id)?;
        }
        template_scope::apply_full_lockdown(state, frame_id, scope)?;
        let inherits = runtime_inherits.as_deref();
        initialize_runtime_frame(state, frame_id, inherits, fire_on_load, &args)?;
        Ok(frame_id)
    })?;
    write_frame_id_again(state, frame_id, args.id)?;
    let frame_val = frame_ref(state, frame_id)?;
    #[cfg(feature = "forbidden-aspects")]
    let frame_val = crate::lua_api::script_object_transfer::project_created_frame(
        state, parent_val, frame_val,
    )?;
    state.push(frame_val);
    Ok(1)
}

/// A frame made by Lua keeps the file and line of its caller (clean-room answer 29).
/// The native record of XML frames and of template children is UNKNOWN.
fn record_creation_site(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    let location = super::real::source_location::capture_source_location(state, None)?;
    if location.is_some()
        && let Some(frame) = borrow_state_mut(state)?.widgets.get_mut_visual(frame_id)
    {
        frame.source_location = location;
    }
    Ok(())
}

/// The frame after which `EnumerateFrames` goes on, or 0 for the first frame.
/// The client ignores an argument that is not a table (clean-room answer 249).
fn enumeration_start(state: &LuaState) -> LuaResult<u64> {
    let current = stack_val(state, 1);
    if !matches!(current, Val::Table(_)) {
        return Ok(0);
    }
    let object = match extract_frame_id(state, current) {
        Some(id) => borrow_state(state)?
            .widgets
            .is_frame(id)
            .map(|frame| (id, frame)),
        None => None,
    };
    match object {
        Some((id, true)) => Ok(id),
        Some((_, false)) => Err(runtime_error(
            "EnumerateFrames: Wrong current object type, expected frame",
        )),
        None => Err(runtime_error(
            "EnumerateFrames: Couldn't find 'this' in current object",
        )),
    }
}

pub fn enumerate_frames(state: &mut LuaState) -> LuaResult<u32> {
    let after_id = enumeration_start(state)?;
    let next_id = {
        let sim = borrow_state(state)?;
        sim.widgets.next_enumerable_id_after(after_id)
    };

    if let Some(next_id) = next_id {
        let frame = frame_ref(state, next_id)?;
        state.push(frame);
    } else {
        state.push(Val::Nil);
    }
    Ok(1)
}

pub(crate) use template_chain::{
    apply_actor_scripts, apply_child_object_template, apply_runtime_template_chain,
    apply_runtime_template_chain_with_frame_overrides, apply_template_scripts, declaration_source,
    fire_template_on_load, first_fast_install_miss, has_named_font_global, is_actor_script_handler,
    key_value_to_val, replay_runtime_template_parent_links, scripts_support_fast_install,
    template_source, unknown_child_template, validate_optional_child_template,
    warn_unknown_named_handler,
};
struct CreateFrameArgs {
    /// The Lua function that error texts name.
    function: &'static str,
    frame_type: String,
    widget_type: WidgetType,
    name: Option<String>,
    parent_val: Val,
    inherits: Option<String>,
    id: Option<i32>,
    template_initializer: Val,
    forbidden: bool,
    initial_flags: Option<InitialFrameFlags>,
}

#[derive(Clone, Copy)]
struct InitialFrameFlags {
    hidden: bool,
}

impl InitialFrameFlags {
    /// `hidden = true` is the `hidden="true"` of an own node after all templates. False and nil
    /// add nothing, so the templates decide. VERIFIED on Retail and PTR, INFERRED
    /// on Forever (item 77).
    fn apply_hidden(self, state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
        use crate::lua_api::frame::methods::core_state::visibility::apply_xml_node_hidden;
        if !self.hidden {
            return Ok(());
        }
        let node = crate::xml::FrameXml {
            hidden: Some(true),
            ..Default::default()
        };
        let state_rc = template_chain::sim_state_rc(state)?;
        apply_xml_node_hidden(state, &state_rc, frame_id, &node, "")
    }
}

/// Consume loader-owned creation flags before templates can execute user Lua.
/// A public CreateFrame from a child OnLoad owns its own initialization.
pub(crate) fn clear_xml_creation_context(state: &mut LuaState) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    sim.suppress_runtime_on_load_depth = 0;
    Ok(())
}

fn fire_options_initial_on_show(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    use crate::lua_api::script_helpers;
    let visible = {
        let sim = borrow_state(state)?;
        sim.widgets.is_ancestor_visible(frame_id)
            && sim.widgets.get(frame_id).is_some_and(|frame| frame.visible)
    };
    if !visible {
        return Ok(());
    }
    let frame = frame_ref(state, frame_id)?;
    let handlers = script_helpers::get_scripts_for_dispatch(state, frame_id, "OnShow");
    script_helpers::for_each_dispatch_script(state, &handlers, &[frame], |state, handler| {
        if let Err(error) = script_helpers::run_script_entry(
            state,
            handler,
            &[frame],
            script_helpers::call_void_function_state,
        ) {
            script_helpers::call_error_handler_state(state, &error.to_string());
        }
        Ok(())
    })
}

fn register_runtime_frame(
    state: &mut LuaState,
    args: &CreateFrameArgs,
    parent_id: u64,
    parent_explicit: bool,
) -> LuaResult<u64> {
    crate::lua_api::globals::create_frame::create_frame_instance(
        state,
        args.widget_type,
        &args.frame_type,
        args.name.clone(),
        (parent_id != 0).then_some(parent_id),
        parent_explicit,
        args.id,
    )
}

fn apply_runtime_frame_templates(
    state: &mut LuaState,
    frame_id: u64,
    runtime_inherits: Option<&str>,
    fire_on_load: bool,
    template_initializer: Val,
    initial_flags: Option<InitialFrameFlags>,
) -> LuaResult<()> {
    template_chain::ensure_runtime_slider_children(state, frame_id)?;
    template_chain::apply_runtime_template_chain_with_initializer(
        state,
        frame_id,
        runtime_inherits,
        fire_on_load,
        template_initializer,
        initial_flags,
    )?;
    replay_runtime_template_parent_links(state, frame_id, runtime_inherits)
}

fn initialize_runtime_frame(
    state: &mut LuaState,
    frame_id: u64,
    runtime_inherits: Option<&str>,
    fire_on_load: bool,
    args: &CreateFrameArgs,
) -> LuaResult<()> {
    clear_xml_creation_context(state)?;
    apply_runtime_frame_templates(
        state,
        frame_id,
        runtime_inherits,
        fire_on_load,
        args.template_initializer,
        args.initial_flags,
    )?;
    let has_options = args.initial_flags.is_some();
    dispatch_runtime_initial_show(state, frame_id, has_options, fire_on_load)
}

/// The client writes a given id again after the creator returns, so it wins over a `SetID` in
/// OnLoad. VERIFIED on Retail, PTR and Forever (item 79), INFERRED on the other clients.
fn write_frame_id_again(state: &mut LuaState, frame_id: u64, id: Option<i32>) -> LuaResult<()> {
    if let Some(id) = id {
        let state_rc = template_chain::sim_state_rc(state)?;
        crate::lua_api::globals::template::direct::set_id(&state_rc, frame_id, id);
    }
    Ok(())
}

fn dispatch_runtime_initial_show(
    state: &mut LuaState,
    frame_id: u64,
    has_options: bool,
    public_creation: bool,
) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    use crate::lua_api::frame::methods::core_state::visibility::dispatch_initial_visibility;
    match (ACTIVE, has_options) {
        (ClientProfile::WowForever, _) if public_creation => {
            dispatch_initial_visibility(state, frame_id)
        }
        (ClientProfile::WowForever, _) | (_, false) => Ok(()),
        (_, true) => fire_options_initial_on_show(state, frame_id),
    }
}

/// VERIFIED for Retail and Forever (clean-room answer 31), INFERRED for the other clients.
const CREATE_FRAME_USAGE: &str =
    r#"Usage: CreateFrame("frameType" [, "name"] [, parent] [, "template"] [, id])"#;

/// The order of the tests is VERIFIED (clean-room answer 435): the types of the arguments, the
/// parent, the empty type, the tainted caller, then the frame type.
fn parse_create_frame_args(state: &mut LuaState, forbidden: bool) -> LuaResult<CreateFrameArgs> {
    let frame_type = match stack_val(state, 1) {
        value @ (Val::Str(_) | Val::Num(_)) => val_to_string(state, value),
        _ => None,
    }
    .ok_or_else(|| caller_error(state, CREATE_FRAME_USAGE))?;
    let raw_name = stack_val(state, 2);
    let name = parse_frame_name(state, raw_name)?;
    let has_name_slot = matches!(raw_name, Val::Str(_) | Val::Num(_) | Val::Nil);
    let parent_val = has_name_slot
        .then_some(stack_val(state, 3))
        .unwrap_or(Val::Nil);
    check_parent(state, parent_val)?;
    let inherits = val_to_string(state, stack_val(state, 4));
    let id = parse_frame_id(stack_val(state, 5));
    let template_initializer = parse_template_initializer(state, stack_val(state, 6))?;
    // The text for an empty type is UNKNOWN: it gets the one of an unknown type.
    if forbidden && !frame_type.is_empty() && !rilua::api::state_is_secure(state) {
        return Err(template_scope::tainted_refusal(state, "CreateFrame"));
    }
    emit_unknown_frame_type_warning(state, &frame_type);
    let widget_type = resolve_runtime_widget_type(state, &frame_type)?;
    Ok(CreateFrameArgs {
        function: "CreateFrame",
        frame_type,
        widget_type,
        name,
        parent_val,
        inherits,
        id,
        template_initializer,
        forbidden,
        initial_flags: None,
    })
}

/// VERIFIED (clean-room answer 435) on Retail, PTR, Forever and Mists: the texts, with the position
/// of the Lua caller.
fn check_parent(state: &LuaState, parent: Val) -> LuaResult<()> {
    if matches!(parent, Val::Nil) {
        return Ok(());
    }
    if !matches!(parent, Val::Table(_)) {
        return Err(caller_error(state, CREATE_FRAME_USAGE));
    }
    let id = extract_frame_id(state, parent);
    let forbidden = {
        let sim = borrow_state(state)?;
        id.filter(|&id| sim.widgets.is_frame(id) == Some(true))
            .and_then(|id| sim.widgets.get(id))
            .map(|frame| frame.forbidden)
    };
    match forbidden {
        None => Err(caller_error(state, "Wrong object type for function")),
        Some(true) if !rilua::api::state_is_secure(state) => Err(caller_error(
            state,
            "Attempt to access forbidden object from code tainted by an AddOn",
        )),
        Some(_) => Ok(()),
    }
}

fn caller_error(state: &LuaState, text: &str) -> rilua::LuaError {
    runtime_error(with_caller_position(state, text.to_owned()))
}

fn parse_frame_name(state: &mut LuaState, raw_name: Val) -> LuaResult<Option<String>> {
    match raw_name {
        Val::Str(_) => Option::<String>::from_stack(state, 2),
        Val::Num(_) => Ok(Some(raw_name.to_string())),
        _ => Ok(None),
    }
}

fn emit_unknown_frame_type_warning(state: &mut LuaState, frame_type: &str) {
    let lower = frame_type.to_ascii_lowercase();
    let nested = match borrow_state(state) {
        Ok(sim) => sim
            .xml_intrinsics
            .get(&lower)
            .is_some_and(|intrinsic| intrinsic.nested),
        Err(_) => false,
    };
    let invalid = resolve_runtime_widget_type_for_name(frame_type).is_err();
    if nested || (invalid && crate::xml::warns_unknown_type(&lower)) {
        crate::lua_api::warnings::queue_warning_state(
            state,
            format!("Unknown frame type: {frame_type}"),
        );
    }
}

fn parse_frame_id(value: Val) -> Option<i32> {
    match value {
        Val::Num(id) => Some(id as i32),
        _ => None,
    }
}

fn parse_template_initializer(state: &LuaState, value: Val) -> LuaResult<Val> {
    let is_xml_frame_creation = borrow_state(state)?.suppress_runtime_on_load_depth > 0;
    let initializer = if is_xml_frame_creation && matches!(value, Val::Function(_)) {
        value
    } else {
        Val::Nil
    };
    Ok(initializer)
}

fn resolve_runtime_widget_type(state: &LuaState, frame_type: &str) -> LuaResult<WidgetType> {
    let screen = borrow_state(state)?.screen_kind;
    let widget_type = client_types::client_creates_type(frame_type, screen)
        .then(|| resolve_runtime_widget_type_for_name(frame_type).ok())
        .flatten();
    widget_type.ok_or_else(|| {
        let brackets = if crate::xml::runtime().create_frame_taint {
            "()"
        } else {
            ""
        };
        let message = format!("CreateFrame{brackets}: Unknown frame type '{frame_type}'");
        template_scope::creation_error(state, message)
    })
}

fn resolve_runtime_widget_type_for_name(frame_type: &str) -> LuaResult<WidgetType> {
    // 12.1.0: addons can no longer create WorldFrame instances; the XML tag
    // fallback to Frame must not leak into CreateFrame.
    if is_non_createable_frame_type(frame_type) {
        return Err(rilua::runtime_error(format!(
            "unknown frame type '{frame_type}'"
        )));
    }
    let mapped_frame_type =
        crate::xml::widget_type_for_tag(frame_type).map(|(widget_type, _)| widget_type);
    let intrinsic_template =
        crate::xml::get_template(frame_type).filter(|entry| entry.frame.intrinsic == Some(true));
    let widget_type_name = mapped_frame_type
        .or_else(|| {
            intrinsic_template
                .as_ref()
                .map(|entry| entry.widget_type.as_str())
        })
        .unwrap_or(frame_type);

    match WidgetType::from_str(widget_type_name) {
        Some(WidgetType::FontString | WidgetType::Texture | WidgetType::Line) | None => Err(
            rilua::runtime_error(format!("unknown frame type '{frame_type}'")),
        ),
        Some(widget_type) => Ok(widget_type),
    }
}

fn is_non_createable_frame_type(frame_type: &str) -> bool {
    frame_type.eq_ignore_ascii_case("WorldFrame")
        || matches!(
            frame_type.to_ascii_lowercase().as_str(),
            "fontstring" | "texture" | "line"
        )
        || is_blob_type_of_another_client(frame_type)
}

/// VERIFIED (wowless product data): Era has the XML tags of the map blob frames, but no such
/// widget types, and warns about them as unknown.
fn is_blob_type_of_another_client(frame_type: &str) -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(ACTIVE, ClientProfile::Era | ClientProfile::Anniversary)
        && matches!(
            frame_type.to_ascii_lowercase().as_str(),
            "archaeologydigsiteframe" | "questpoiframe" | "scenariopoiframe"
        )
}

fn resolve_frame_name(
    state: &mut LuaState,
    name: Option<String>,
    parent_id: u64,
    parent_explicit: bool,
) -> LuaResult<Option<String>> {
    let Some(name) = name else {
        return Ok(None);
    };
    let named_by = (parent_explicit && parent_id != 0).then_some(parent_id);
    let sim = borrow_state(state)?;
    Ok(Some(expand_parent_name(&sim, named_by, &name).into_owned()))
}

fn resolve_parent_id(state: &mut LuaState, parent_val: Val) -> LuaResult<(u64, bool)> {
    let parent_explicit = !matches!(parent_val, Val::Nil);
    let parent_id = if parent_explicit {
        extract_frame_id(state, parent_val)
            .ok_or_else(|| rilua::runtime_error("CreateFrame parent must be a frame or nil"))?
    } else {
        0
    };
    Ok((parent_id, parent_explicit))
}

/// 12.1.0: "Addons no longer create AuraButtons directly." INFERRED: an intrinsic
/// declared inside a `useForbiddenObjectTable` ScopedModifier without
/// `allowUntaintedCreation="true"` (AuraButton, unlike AuraContainer) can only be
/// created by untainted callers.
fn ensure_untainted_creation_allowed(state: &LuaState, frame_type: &str) -> LuaResult<()> {
    let Some(intrinsic) =
        crate::xml::widget_type_for_tag(frame_type).and_then(|(_, intrinsic)| intrinsic)
    else {
        return Ok(());
    };
    let restricted = crate::xml::get_template(intrinsic).is_some_and(|entry| {
        entry.frame.intrinsic == Some(true)
            && entry.frame.use_forbidden_object_table
            && !entry.frame.allow_untainted_creation
    });
    if restricted && !rilua::api::state_is_secure(state) {
        return Err(runtime_error(format!(
            "CreateFrame: {frame_type} cannot be created by addons"
        )));
    }
    Ok(())
}

fn build_runtime_inherits(frame_type: &str, explicit_inherits: Option<&str>) -> Option<String> {
    let registered_intrinsic = crate::xml::widget_type_for_tag(frame_type)
        .and_then(|(_, intrinsic)| intrinsic)
        .or_else(|| {
            crate::xml::get_template(frame_type)
                .filter(|entry| entry.frame.intrinsic == Some(true))
                .map(|_| frame_type)
        });
    template_chain::build_child_inherits(registered_intrinsic, explicit_inherits)
}

// ---------------------------------------------------------------------------
// Global frames registration
// ---------------------------------------------------------------------------

pub fn register_global_frames(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let named_frames = {
        let sim = borrow_state(state)?;
        sim.widgets
            .named_frames()
            .map(|(id, name)| (id, name.clone()))
            .collect::<Vec<_>>()
    };
    for (id, name) in named_frames {
        let frame_val = frame_ref(state, id)?;
        if name == "UIParent" && crate::client_profile::is_active_retail_12_1_5() {
            publish_retail_ui_parent_name(state, frame_val)?;
        } else {
            set_global_raw(state, &name, frame_val);
        }
    }
    Ok(())
}

/// Publish the Retail bootstrap UIParent name through the secure named-frame route.
/// R88t verifies creation-policy flag 32, same-object publication, and preservation of existing names. Evidence: pr46-49-decomp-answers.md, sections R88t.
fn publish_retail_ui_parent_name(state: &mut LuaState, frame: Val) -> LuaResult<()> {
    let global = Val::Table(state.global);
    if crate::lua_api::methods::table_get(state, global, "UIParent").is_nil() {
        set_global_raw(state, "UIParent", frame.clone());
    }

    let Val::Table(secureenv) = crate::lua_api::methods::registry_get(state, "__secureenv") else {
        return Ok(());
    };
    if crate::lua_api::methods::table_get(state, Val::Table(secureenv), "UIParent").is_nil() {
        crate::lua_api::globals::security::set_secure_env_key_state(state, "UIParent", frame)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// register_all
// ---------------------------------------------------------------------------

/// Register all globals from create_frame.rs, global_frames.rs, and dropdown_api.rs
/// onto the rilua Lua state.
pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    super::loader_script_bindings::register_all(lua)?;
    register_frame_creation_globals(lua)?;
    register_global_frame_queries(lua)?;
    register_dropdown_globals(lua)
}

fn register_frame_creation_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    // UNKNOWN (R88k.7): retained secure allowlist entry; native flags are not established. Evidence: pr46-49-decomp-answers.md, sections R88k.7.
    super::security::register_unknown_allowlist_function(lua, "CreateFrame", create_frame)?;
    if crate::client_profile::registers_retail_12_1_models() {
        // VERIFIED (R88i.1, R88k.7): Retail native pair-list registration has no per-name flag. Evidence: pr46-49-decomp-answers.md, sections R88i.1, R88k.7.
        super::security::register_pair_list_function(
            lua,
            "GetFrameMetatable",
            super::real::widget_metatables::frame_metatable,
        )?;
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    LuaApiMut::register_function(
        lua,
        "CreateFrameWithOptions",
        options::create_frame_with_options,
    )?;
    // VERIFIED on Retail, PTR, Forever and Mists (answer 435), in both environments; the stock
    // Blizzard_EnvironmentCleanup removes the public name. ASSUMPTION: Era and Anniversary follow
    // Mists. No stock file of Wrath uses the name.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        super::security::register_native_function_with_flags(
            lua,
            "CreateForbiddenFrame",
            create_forbidden_frame,
            3,
        )?;
    }
    super::real::widget_metatables::register(lua)?;
    LuaApiMut::register_function(lua, "CreateWindow", simple_window::create_window)
}

fn register_global_frame_queries(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "EnumerateFrames", enumerate_frames)?;
    register_global_frames(lua)
}

fn register_dropdown_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    dropdown_api::register_dropdown_constants(lua)?;
    dropdown_api::register_dropdown_mutators(lua)?;
    dropdown_api::register_dropdown_selections(lua)?;
    dropdown_api::register_dropdown_queries(lua)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn create_frame_registers_named_global_and_parent() {
        let env = WowLuaEnv::new().expect("env");

        env.exec(
            r#"
            local child = CreateFrame("Frame", "RiluaCreateFrameChild", UIParent)
            assert(child ~= nil, "CreateFrame should return a frame")
            assert(type(child) == "table", "CreateFrame should expose frames as tables")
            assert(RiluaCreateFrameChild == child, "named frame should be global")
            assert(child:GetParent() == UIParent, "parent should be assigned")
        "#,
        )
        .expect("CreateFrame should create a named child frame");

        let parent_name: Option<String> = env
            .eval("local p = RiluaCreateFrameChild:GetParent(); return p and p:GetName()")
            .expect("eval parent name");
        assert_eq!(parent_name.as_deref(), Some("UIParent"));
    }

    #[test]
    fn create_frame_accepts_intrinsic_widget_aliases() {
        let env = WowLuaEnv::new().expect("env");

        let result: String = env
            .eval(
                r#"
                local dropdown = CreateFrame("DropDownToggleButton", "RuntimeDropDownToggle", UIParent)
                local eventButton = CreateFrame("EventButton", "RuntimeEventButton", UIParent)
                return table.concat({
                    dropdown:GetObjectType(),
                    tostring(dropdown:IsObjectType("Button")),
                    eventButton:GetObjectType(),
                    tostring(eventButton:IsObjectType("Button")),
                }, "|")
            "#,
            )
            .expect("CreateFrame should accept intrinsic aliases");

        assert_eq!(result, "Button|true|Button|true");
    }

    #[test]
    fn create_frame_named_ui_parent_preserves_existing_global() {
        let env = WowLuaEnv::new().expect("env");

        let result: String = env
            .eval(
                r#"
                local original = UIParent
                local replacement = CreateFrame("Frame", "UIParent")

                if UIParent ~= original then
                    return "global_replaced"
                end
                if replacement == original then
                    return "returned_original"
                end

                local ok, err = pcall(function()
                    replacement:SetAllPoints(UIParent)
                end)
                if not ok then
                    return "set_all_points_failed:" .. tostring(err)
                end

                return "ok"
            "#,
            )
            .expect("duplicate UIParent CreateFrame probe");

        assert_eq!(
            result, "ok",
            "CreateFrame(\"Frame\", \"UIParent\") must not clobber the existing global UIParent: {result}"
        );
    }

    #[test]
    fn create_frame_omitted_parent_is_nil() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            assert(CreateFrame("Frame"):GetParent() == nil)
            assert(CreateFrame("Frame", nil):GetParent() == nil)
            assert(CreateFrame("Frame", "OmittedParentProbe"):GetParent() == nil)
            local usage = 'Usage: CreateFrame("frameType" [, "name"] [, parent] [, "template"] [, id])'
            for _, parent in ipairs({ "UIParent", 5 }) do
                local ok, message = pcall(CreateFrame, "Frame", nil, parent)
                assert(not ok and message:sub(-#usage) == usage, tostring(message))
            end
            "#,
        )
        .expect("a missing parent stays missing and a wrong one is refused");
    }

    #[test]
    fn enumerate_frames_walks_created_frames() {
        let env = WowLuaEnv::new().expect("env");

        let result: String = env
            .eval(
                r#"
                local first = EnumerateFrames()
                if first == nil then
                    return "missing_first"
                end

                local second = EnumerateFrames(first)
                if second == nil or second == first then
                    return "missing_second"
                end

                local target = CreateFrame("Frame", "EnumerateFramesTarget", UIParent)
                local object = EnumerateFrames()
                while object do
                    if object == target then
                        return "ok"
                    end
                    object = EnumerateFrames(object)
                end
                return "target_not_found"
            "#,
            )
            .expect("EnumerateFrames should be callable");

        assert_eq!(result, "ok");
    }

    #[test]
    fn enumerate_frames_skips_forbidden_frames() {
        let env = WowLuaEnv::new().expect("env");

        let result: (bool, bool, bool) = env
            .eval(
                r#"
                local forbidden = CreateFrame("Frame", "EnumerateForbiddenProbe", UIParent)
                forbidden:SetForbidden(true)
                local visible = CreateFrame("Frame", "EnumerateVisibleProbe", UIParent)

                local sawForbidden = false
                local sawVisible = false
                local object = EnumerateFrames()
                while object do
                    if object == forbidden then
                        sawForbidden = true
                    end
                    if object == visible then
                        sawVisible = true
                    end
                    object = EnumerateFrames(object)
                end

                return sawForbidden, sawVisible, forbidden:IsForbidden()
            "#,
            )
            .expect(
                "EnumerateFrames should skip forbidden frames without invalidating direct handles",
            );

        assert_eq!(
            result,
            (false, true, true),
            "forbidden frames should remain directly usable but hidden from EnumerateFrames"
        );
    }
}
