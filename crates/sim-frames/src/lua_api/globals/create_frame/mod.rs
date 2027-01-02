//! rilua RustFn equivalents for global functions from create_frame.rs,
//! global_frames.rs, and dropdown_api.rs.
//!
//! Each public function is a `rilua::RustFn` compatible signature:
//!   `fn foo(state: &mut LuaState) -> LuaResult<u32>`
//! Args start at index 1 (no self).
//!
//! `register_all` registers all globals on a rilua Lua state.

pub mod client_types;
pub mod dropdown_api;
pub mod dropdown_children;
pub mod helpers;
pub mod helpers_shared;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod options;
pub mod simple_window;
pub mod template_chain;
pub mod template_scope;
pub mod template_use;
pub(crate) use helpers_shared::{
    create_frame_instance, expand_parent_name, mark_frame_uses_forbidden_object_table,
    naming_parent, replace_parent_prefix,
};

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

pub fn limit_deferral_to_xml_creation(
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

pub fn restore_xml_creation_deferral(
    state: &mut LuaState,
    previous: Option<bool>,
) -> LuaResult<()> {
    let Some(previous) = previous else {
        return Ok(());
    };
    let mut sim = borrow_state_mut(state)?;
    sim.defer_xml_frame_anchors = previous;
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

pub(crate) use template_chain::has_named_font_global;
pub(crate) use template_chain::unknown_child_template;
pub struct CreateFrameArgs {
    pub frame_type: String,
    widget_type: WidgetType,
    pub name: Option<String>,
    pub parent_val: Val,
    pub inherits: Option<String>,
    pub id: Option<i32>,
    pub template_initializer: Val,
    pub forbidden: bool,
    pub template_scope: crate::xml::TemplateScope,
    pub initial_flags: Option<InitialFrameFlags>,
}

#[derive(Clone, Copy)]
pub struct InitialFrameFlags {
    hidden: bool,
}

impl InitialFrameFlags {
    /// `hidden = true` is the `hidden="true"` of an own node after all templates. False and nil
    /// add nothing, so the templates decide. VERIFIED on Retail and PTR, INFERRED
    /// on Forever (item 77).
    fn apply_hidden(self, state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
        use crate::lua_api::frame::methods::core_state::visibility::apply_xml_node_visibility;
        if !self.hidden {
            return Ok(());
        }
        let node = crate::xml::FrameXml {
            hidden: Some(true),
            ..Default::default()
        };
        let state_rc = template_chain::sim_state_rc(state)?;
        apply_xml_node_visibility(state, &state_rc, frame_id, &node, "")
    }
}

/// Consume loader-owned creation flags before templates can execute user Lua.
/// A public CreateFrame from a child OnLoad owns its own initialization.
pub fn clear_xml_creation_context(state: &mut LuaState) -> LuaResult<()> {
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
        let _ = script_helpers::run_script_entry_reporting(
            state,
            script_helpers::ScriptRun::STORED,
            handler,
            &[frame],
        );
        Ok(())
    })
}

pub fn register_runtime_frame(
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

/// The client writes a given id again after the creator returns, so it wins over a `SetID` in
/// OnLoad. VERIFIED on Retail, PTR and Forever (item 79), INFERRED on the other clients.
pub fn write_frame_id_again(state: &mut LuaState, frame_id: u64, id: Option<i32>) -> LuaResult<()> {
    if let Some(id) = id {
        let state_rc = template_chain::sim_state_rc(state)?;
        crate::lua_api::globals::template::direct::set_id(&state_rc, frame_id, id);
    }
    Ok(())
}

pub fn dispatch_runtime_initial_show(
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
/// parent, the empty type, the tainted caller, the templates (answer 682), then the frame type.
pub fn parse_create_frame_args(
    state: &mut LuaState,
    forbidden: bool,
) -> LuaResult<CreateFrameArgs> {
    let frame_type = match stack_val(state, 1) {
        value @ Val::Str(_) => val_to_string(state, value),
        value @ Val::Num(_) => Some(value.to_string()),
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
    let mut inherits = val_to_string(state, stack_val(state, 4));
    let id = parse_frame_id(stack_val(state, 5));
    let template_initializer = parse_template_initializer(state, stack_val(state, 6))?;
    // The text for an empty type is UNKNOWN: it gets the one of an unknown type.
    if forbidden && !frame_type.is_empty() && !rilua::api::state_is_secure(state) {
        return Err(template_scope::tainted_refusal(state, "CreateFrame"));
    }
    if frame_type.is_empty() {
        resolve_runtime_widget_type(state, &frame_type)?;
    }
    let template_scope = template_scope::requested_scope(state, "CreateFrame", &mut inherits)?;
    emit_unknown_frame_type_warning(state, &frame_type);
    let widget_type = resolve_runtime_widget_type(state, &frame_type)?;
    Ok(CreateFrameArgs {
        frame_type,
        widget_type,
        name,
        parent_val,
        inherits,
        id,
        template_initializer,
        forbidden,
        template_scope,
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

pub fn resolve_frame_name(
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

pub fn resolve_parent_id(state: &mut LuaState, parent_val: Val) -> LuaResult<(u64, bool)> {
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
pub fn ensure_untainted_creation_allowed(state: &LuaState, frame_type: &str) -> LuaResult<()> {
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

pub fn build_runtime_inherits(frame_type: &str, explicit_inherits: Option<&str>) -> Option<String> {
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
        if name == "UIParent" && crate::client_profile::has_secure_publication_table() {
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

pub fn register_global_frame_queries(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "EnumerateFrames", enumerate_frames)?;
    register_global_frames(lua)
}
