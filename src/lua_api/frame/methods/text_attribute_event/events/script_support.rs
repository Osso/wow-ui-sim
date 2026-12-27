//! Which scripts an object takes, and the errors for all other names
//! (clean-room answers 187, 251 and 254).

mod wrath;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, frame_native_widget};
use crate::widget::WidgetType;
use rilua::vm::state::LuaState;
use rilua::{LuaError, LuaResult, runtime_error};
use sim_data_profile::native_widget::NativeWidget;

#[derive(Clone, Copy)]
pub(super) enum ScriptMethod {
    Set,
    Hook,
    Get,
}

impl ScriptMethod {
    fn name(self) -> &'static str {
        match self {
            Self::Set => "SetScript",
            Self::Hook => "HookScript",
            Self::Get => "GetScript",
        }
    }

    fn usage(self) -> &'static str {
        match self {
            Self::Set => "self:SetScript(scriptTypeName [, script])",
            Self::Hook => "local success = self:HookScript(scriptTypeName, script [, bindingType])",
            Self::Get => "local script = self:GetScript(scriptTypeName [, bindingType])",
        }
    }
}

enum ScriptLookup<'a> {
    /// The name in the spelling of the client.
    Supported(&'a str),
    /// The client has the script, but not for this object.
    OtherType,
    /// The client has no such script.
    Unknown,
}

fn look_up_script<'a>(
    state: &LuaState,
    frame_id: u64,
    name: &'a str,
) -> LuaResult<ScriptLookup<'a>> {
    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(frame_id) else {
        return Ok(ScriptLookup::Unknown);
    };
    let Some(widget) = frame_native_widget(frame)? else {
        return Ok(if wrath::supports(frame, name) {
            ScriptLookup::Supported(name)
        } else {
            ScriptLookup::Unknown
        });
    };
    Ok(match widget.script(name) {
        Some(script) => ScriptLookup::Supported(script),
        None if NativeWidget::any_script(name).is_some() => ScriptLookup::OtherType,
        None => ScriptLookup::Unknown,
    })
}

pub(super) fn script_supported(state: &LuaState, frame_id: u64, name: &str) -> LuaResult<bool> {
    let lookup = look_up_script(state, frame_id, name)?;
    Ok(matches!(lookup, ScriptLookup::Supported(_)))
}

/// Whether the client has a script of this name for any object type.
pub(crate) fn client_has_script(name: &str) -> bool {
    if ACTIVE == ClientProfile::Wrath {
        return wrath::client_has_script(name);
    }
    NativeWidget::any_script(name).is_some()
}

/// Whether every frame takes this XML script, so that no frame needs the test
/// of [`accept_xml_script`]: each frame type inherits the scripts of `Frame`.
pub(crate) fn every_frame_accepts_xml_script(name: &str) -> bool {
    if ACTIVE == ClientProfile::Wrath {
        return !wrath::judges_xml_script(name);
    }
    NativeWidget::find("Frame").is_some_and(|frame| frame.script(name).is_some())
}

/// Whether XML installs a script of the client on this object. If not, this
/// queues the native warning.
pub(crate) fn accept_xml_script(
    state: &mut LuaState,
    frame_id: u64,
    name: &str,
) -> LuaResult<bool> {
    let judged = ACTIVE != ClientProfile::Wrath || wrath::judges_xml_script(name);
    if !judged || script_supported(state, frame_id, name)? {
        return Ok(true);
    }
    let owner = super::script_owner_label(state, frame_id);
    crate::lua_api::warnings::queue_unknown_script_element_state(state, &owner, name);
    Ok(false)
}

/// The script that `method` changes, or the error of the client.
pub(super) fn required_script<'a>(
    state: &LuaState,
    frame_id: u64,
    method: ScriptMethod,
    name: &'a str,
) -> LuaResult<&'a str> {
    match look_up_script(state, frame_id, name)? {
        ScriptLookup::Supported(script) => Ok(script),
        ScriptLookup::OtherType => Err(other_type_error(state, frame_id, method, name)),
        ScriptLookup::Unknown => Err(unknown_script_error(state, frame_id, method, name)),
    }
}

/// The script that GetScript reads. `None`: GetScript returns no values.
pub(super) fn readable_script<'a>(
    state: &LuaState,
    frame_id: u64,
    name: &'a str,
) -> LuaResult<Option<&'a str>> {
    if ACTIVE == ClientProfile::Wrath && !is_wrath_editbox_arrow(state, frame_id, name)? {
        return Ok(Some(name));
    }
    match look_up_script(state, frame_id, name)? {
        ScriptLookup::OtherType if !raises_one_error_for_all_names() => Ok(None),
        _ => required_script(state, frame_id, ScriptMethod::Get, name).map(Some),
    }
}

pub(super) fn is_wrath_editbox_arrow(
    state: &LuaState,
    frame_id: u64,
    name: &str,
) -> LuaResult<bool> {
    if ACTIVE != ClientProfile::Wrath || name != "OnArrowPressed" {
        return Ok(false);
    }
    Ok(borrow_state(state)?
        .widgets
        .get(frame_id)
        .is_some_and(|frame| frame.widget_type == WidgetType::EditBox))
}

/// VERIFIED for Mists. INFERRED for Era and Anniversary.
fn raises_one_error_for_all_names() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    )
}

/// VERIFIED for Retail and Forever (clean-room answer 254). INFERRED for PTR.
fn other_type_error(state: &LuaState, frame_id: u64, method: ScriptMethod, name: &str) -> LuaError {
    if raises_one_error_for_all_names() {
        return missing_script_error(state, frame_id, method, name);
    }
    let owner = super::script_owner_label(state, frame_id);
    let taint = rilua::api::stack_taint_origin(state)
        .map(|origin| format!("\nLua Taint: {origin}"))
        .unwrap_or_default();
    runtime_error(format!(
        "{owner}:{}(): Cannot assign script handler for '{}' (script type not supported by this object){taint}",
        method.name(),
        name.to_ascii_lowercase(),
    ))
}

fn unknown_script_error(
    state: &LuaState,
    frame_id: u64,
    method: ScriptMethod,
    name: &str,
) -> LuaError {
    if ACTIVE == ClientProfile::Wrath {
        // The native text is UNKNOWN.
        return runtime_error(format!("invalid script handler '{name}'"));
    }
    if raises_one_error_for_all_names() {
        return missing_script_error(state, frame_id, method, name);
    }
    // INFERRED: the argument number and the '?'.
    runtime_error(format!(
        "bad argument #2 to '?' (Usage: {})",
        method.usage()
    ))
}

fn missing_script_error(
    state: &LuaState,
    frame_id: u64,
    method: ScriptMethod,
    name: &str,
) -> LuaError {
    let owner = super::script_owner_label(state, frame_id);
    let method = method.name();
    runtime_error(format!(
        "{owner}:{method}(): Doesn't have a \"{name}\" script"
    ))
}
