//! Native forbidden-aspect state and XML declarations.

use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::table_get;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// Whether UntrustedScriptExecution (any handler) or UntrustedLayoutScriptExecution
/// (layout handlers such as OnSizeChanged) suppresses addon-installed handlers on this
/// frame. Inheritance to children and anchored frames is already folded into the
/// frame's own mask.
pub fn suppresses_untrusted_handler(
    state: &mut LuaState,
    frame_id: u64,
    layout_handler: bool,
) -> LuaResult<bool> {
    let mask = borrow_state(state)?
        .widgets
        .get(frame_id)
        .map_or(0, |frame| frame.forbidden_aspects);
    if mask == 0 {
        return Ok(false);
    }
    let mut blocking = resolve_aspect(state, "UntrustedScriptExecution")?;
    if layout_handler {
        blocking |= resolve_aspect(state, "UntrustedLayoutScriptExecution")?;
    }
    Ok(mask & blocking != 0)
}

/// A handler is addon-installed when its closure carries addon taint. INFERRED: the
/// page's "lives in the Forbidden Partition and execution is untainted" is modeled as
/// the handler closure being untainted; the dispatching stack is not consulted, because
/// Blizzard intrinsic OnLoad handlers must still run for frames created by addons.
pub fn is_addon_installed_handler(state: &mut LuaState, handler: Val) -> bool {
    let Val::Function(closure) = handler else {
        return false;
    };
    rilua::stdlib::taint::get_closure_taint(state, closure).is_some()
        || crate::lua_api::script_helpers::chained_handler_is_addon_installed(state, handler)
}

pub fn resolve_aspect(state: &mut LuaState, name: &str) -> LuaResult<u64> {
    let enums = table_get(state, Val::Table(state.global), "Enum");
    let aspects = table_get(state, enums, "ForbiddenAspect");
    match table_get(state, aspects, name) {
        Val::Num(value) if value.is_finite() && value > 0.0 && value.fract() == 0.0 => {
            Ok(value as u64)
        }
        _ => Err(runtime_error(unknown_aspect_message(name))),
    }
}

/// Only the 12.1.7 (PTR) client carries "Unknown forbidden aspect '%s'". Retail and
/// Forever have no such string; their UI.xsd:129 `FORBIDDENASPECT` enumeration makes an
/// unknown name a load-time schema violation whose native wording is UNKNOWN, so the
/// simulator keeps its own best-guess load error there.
fn unknown_aspect_message(name: &str) -> String {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Ptr => format!("Unknown forbidden aspect '{name}'"),
        _ => format!("Unknown forbidden aspect '{name}' in active Enum.ForbiddenAspect"),
    }
}
