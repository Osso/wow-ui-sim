//! Native forbidden-aspect state and XML declarations.

use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
pub(crate) use sim_base::lua_api::frame::methods::forbidden_aspects::is_addon_installed_handler;
pub(crate) use sim_base::lua_api::frame::methods::forbidden_aspects::resolve_aspect;
pub(crate) use sim_base::lua_api::frame::methods::forbidden_aspects::suppresses_untrusted_handler;

#[cfg(feature = "forbidden-aspects")]
pub(crate) const INHERITANCE_PARENT: u64 = 1;
#[cfg(feature = "forbidden-aspects")]
pub(crate) const INHERITANCE_LAYOUT: u64 = 2;

#[cfg(feature = "forbidden-aspects")]
pub(crate) fn stored_forbidden_aspects(state: &LuaState, frame_id: u64) -> LuaResult<u64> {
    let sim = borrow_state(state)?;
    let frame = sim
        .widgets
        .get(frame_id)
        .ok_or_else(|| runtime_error("forbidden-aspect object does not exist"))?;
    Ok(frame.forbidden_aspects)
}

/// Forbidden aspects restrict addon (tainted) callers only: the 12.1.0 notes say they
/// "prevent addons from using certain functionality", and Blizzard's own secure
/// `AuraContainerPrivateMixin:UpdateEventRegistrations` registers events on
/// AuraContainers, which carry the EventRegistrations aspect.
pub(crate) fn ensure_forbidden_aspect_absent(
    state: &mut LuaState,
    frame_id: u64,
    aspect_name: &str,
) -> LuaResult<()> {
    let mask = borrow_state(state)?
        .widgets
        .get(frame_id)
        .map_or(0, |frame| frame.forbidden_aspects);
    ensure_mask_allows_aspect(state, mask, aspect_name)
}

pub(crate) fn ensure_mask_allows_aspect(
    state: &mut LuaState,
    mask: u64,
    aspect_name: &str,
) -> LuaResult<()> {
    if mask == 0 || rilua::api::state_is_secure(state) {
        return Ok(());
    }
    let aspect = resolve_aspect(state, aspect_name)?;
    if mask & aspect == 0 {
        return Ok(());
    }
    // Native template (S9 (d)); an insecure stack always carries a taint origin.
    let origin = rilua::api::stack_taint_origin(state).unwrap_or_default();
    Err(runtime_error(format!(
        "Function call not permitted due to forbidden aspect '{aspect_name}' (execution tainted by '{origin}')"
    )))
}

/// HookScript chain gate. A chain mixes handlers installed by different callers,
/// so each component is checked when it runs.
pub(crate) fn hook_component_allowed(
    state: &mut LuaState,
    frame_id: u64,
    layout_handler: bool,
    component: Val,
) -> LuaResult<bool> {
    Ok(
        !suppresses_untrusted_handler(state, frame_id, layout_handler)?
            || !is_addon_installed_handler(state, component),
    )
}

/// AlwaysPropagateInput forces mouse and keyboard propagation for this frame.
pub fn input_propagation_forced(state: &mut LuaState, frame_id: u64) -> LuaResult<bool> {
    let mask = borrow_state(state)?
        .widgets
        .get(frame_id)
        .map_or(0, |frame| frame.forbidden_aspects);
    if mask == 0 {
        return Ok(false);
    }
    Ok(mask & resolve_aspect(state, "AlwaysPropagateInput")? != 0)
}

/// Read effective propagation without rewriting the caller's stored preference.
pub fn read_keyboard_input_propagation(state: &mut LuaState, frame_id: u64) -> LuaResult<bool> {
    let requested = borrow_state(state)?
        .widgets
        .get(frame_id)
        .is_some_and(|frame| frame.propagate_keyboard_input);
    Ok(requested || input_propagation_forced(state, frame_id)?)
}

pub(crate) fn add_forbidden_aspects(
    state: &mut LuaState,
    frame_id: u64,
    mask: u64,
) -> LuaResult<()> {
    if mask == 0 {
        return Ok(());
    }
    let reset = resolve_aspect(state, "SetToDefaults")?;
    let layout = resolve_aspect(state, "UntrustedLayoutScriptExecution")?;
    let hierarchy = resolve_aspect(state, "UntrustedScriptExecution")?
        | layout
        | resolve_aspect(state, "AlwaysPropagateInput")?;
    let mut sim = borrow_state_mut(state)?;
    let frame = sim
        .widgets
        .get_mut(frame_id)
        .ok_or_else(|| runtime_error("forbidden-aspect object does not exist"))?;
    frame.forbidden_aspects |= mask | reset;
    frame.inheritable_forbidden_aspects_parent |= mask & hierarchy;
    frame.inheritable_forbidden_aspects_layout |= mask & layout;
    // INFERRED: parent-inheritable aspects reach existing descendants too, not
    // only children parented afterwards (e.g. a tooltip's NineSlice once the
    // tooltip adopts an aura button's layout aspects).
    let inherited = mask & hierarchy;
    let mut pending = frame.children.clone();
    while let Some(child_id) = pending.pop() {
        let Some(child) = sim.widgets.get_mut(child_id) else {
            continue;
        };
        child.forbidden_aspects |= inherited | reset;
        child.inheritable_forbidden_aspects_parent |= inherited;
        child.inheritable_forbidden_aspects_layout |= inherited & layout;
        pending.extend(child.children.iter().copied());
    }
    Ok(())
}

pub fn apply_xml_forbidden_aspects(
    state: &mut LuaState,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
) -> LuaResult<()> {
    let mut mask = 0;
    if frame.intrinsic == Some(true) {
        for aspect in native_intrinsic_aspects(frame.name.as_deref()) {
            mask |= resolve_aspect(state, aspect)?;
        }
    }
    if let Some(aspects) = frame.forbidden_aspects() {
        for aspect in &aspects.aspects {
            mask |= resolve_aspect(state, &aspect.aspect)?;
        }
    }
    add_forbidden_aspects(state, frame_id, mask)
}

/// Aspects the client applies natively to intrinsics whose XML declares none.
fn native_intrinsic_aspects(intrinsic: Option<&str>) -> &'static [&'static str] {
    match intrinsic {
        // 12.1.0: "Aura Containers have had the EventRegistrations Forbidden Aspect applied."
        Some("AuraContainer") => &["EventRegistrations"],
        _ => &[],
    }
}

#[cfg(feature = "forbidden-aspects")]
pub(crate) fn stored_inheritable_forbidden_aspects(
    state: &LuaState,
    frame_id: u64,
    inheritance: u64,
) -> LuaResult<u64> {
    let sim = borrow_state(state)?;
    let frame = sim
        .widgets
        .get(frame_id)
        .ok_or_else(|| runtime_error("forbidden-aspect object does not exist"))?;
    let mut mask = 0;
    if inheritance & INHERITANCE_PARENT != 0 {
        mask |= frame.inheritable_forbidden_aspects_parent;
    }
    if inheritance & INHERITANCE_LAYOUT != 0 {
        mask |= frame.inheritable_forbidden_aspects_layout;
    }
    Ok(mask)
}

#[cfg(feature = "forbidden-aspects")]
pub(crate) fn ensure_forbidden_aspects_already_owned(
    state: &mut LuaState,
    frame_id: u64,
    source_frame_id: u64,
    inheritance: u64,
) -> LuaResult<()> {
    let source_aspects = stored_inheritable_forbidden_aspects(state, source_frame_id, inheritance)?;
    let frame_aspects = stored_forbidden_aspects(state, frame_id)?;
    let gained = source_aspects & !frame_aspects;
    if gained == 0 {
        return Ok(());
    }
    let relation = if inheritance & INHERITANCE_PARENT != 0 {
        "Reparenting disallowed as child"
    } else {
        "Anchoring disallowed as dependent"
    };
    Err(runtime_error(format!(
        "{relation} object would inherit forbidden aspects: {}",
        aspect_names(gained)
    )))
}

/// R88n.7 checks these inherited aspects for AddFontStrings parent changes.
#[cfg(all(feature = "forbidden-aspects", feature = "forbidden-animation-aspects"))]
const ADD_FONT_STRINGS_PARENT_ASPECTS: &[&str] = &[
    "UntrustedScriptExecution",
    "UntrustedLayoutScriptExecution",
    "AlwaysPropagateInput",
    "ScriptedInput",
    "QueryFocus",
    "QueryAnimationProgress",
];

#[cfg(all(
    feature = "forbidden-aspects",
    not(feature = "forbidden-animation-aspects")
))]
const ADD_FONT_STRINGS_PARENT_ASPECTS: &[&str] = &[
    "UntrustedScriptExecution",
    "UntrustedLayoutScriptExecution",
    "AlwaysPropagateInput",
    "ScriptedInput",
    "QueryFocus",
];

/// Check the native ChangeParent restriction without assigning a new parent.
#[cfg(feature = "forbidden-aspects")]
pub(crate) fn ensure_add_font_strings_parent_change_allowed(
    state: &mut LuaState,
    child_id: u64,
    tooltip_id: u64,
) -> LuaResult<()> {
    ensure_forbidden_aspect_absent(state, child_id, "ChangeParent")?;
    let (child_aspects, tooltip_aspects) = {
        let sim = borrow_state(state)?;
        let child_aspects = sim
            .widgets
            .get(child_id)
            .map_or(0, |frame| frame.forbidden_aspects);
        let tooltip_aspects = sim
            .widgets
            .get(tooltip_id)
            .map_or(0, |frame| frame.forbidden_aspects);
        (child_aspects, tooltip_aspects)
    };
    let mut gained_aspects = 0;
    for aspect_name in ADD_FONT_STRINGS_PARENT_ASPECTS {
        let aspect = resolve_aspect(state, aspect_name)?;
        gained_aspects |= tooltip_aspects & aspect & !child_aspects;
    }
    if gained_aspects == 0 {
        return Ok(());
    }
    Err(runtime_error(format!(
        "Reparenting disallowed as child object would inherit forbidden aspects: {}",
        aspect_names(gained_aspects)
    )))
}

/// Best-guess slot content: the gained aspects' `Enum.ForbiddenAspect` names, in bit
/// order, joined by ", ". The native slot content is UNKNOWN.
#[cfg(feature = "forbidden-aspects")]
fn aspect_names(mask: u64) -> String {
    crate::lua_api::globals::enum_data::FORBIDDEN_ASPECT
        .1
        .iter()
        .filter(|(_, bit)| mask & *bit as u64 != 0)
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(", ")
}
