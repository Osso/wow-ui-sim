//! `CreateFrame` with templates that a `ScopedModifier` marks `forbidden` or `fullLockdown`.
//! See docs/specs/forbidden-template-scope.md.
use super::CreateFrameArgs;
use crate::lua_api::globals::real::source_location::with_caller_position;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::taint::error_with_taint_if_tainted;
use crate::xml::{TemplateScope, get_template_scope};
use rilua::vm::state::LuaState;
use rilua::{LuaError, LuaResult, runtime_error};

/// Combine the marks of the templates that a Lua call names, and refuse a tainted caller when
/// there is one. VERIFIED (request 436): the templates that these inherit do not count.
/// An XML frame has the marks of its own scope only (request 85, INFERRED).
pub(super) fn requested_scope(
    state: &LuaState,
    args: &mut CreateFrameArgs,
    called_from_lua: bool,
) -> LuaResult<TemplateScope> {
    let mut combined = TemplateScope::default();
    let Some(inherits) = args.inherits.take_if(|_| called_from_lua) else {
        return Ok(combined);
    };
    let names = template_names(&inherits);
    for scope in names.iter().copied().filter_map(get_template_scope) {
        combined.forbidden |= scope.forbidden;
        combined.full_lockdown |= scope.full_lockdown;
    }
    // The template chain splits at commas only.
    args.inherits = Some(names.join(", "));
    let marked = combined.forbidden || combined.full_lockdown;
    if marked && !rilua::api::state_is_secure(state) {
        return Err(tainted_refusal(state, args.function));
    }
    Ok(combined)
}

/// The client splits the list at spaces and commas. VERIFIED (request 436).
fn template_names(names: &str) -> Vec<&str> {
    names
        .split([' ', ','])
        .filter(|name| !name.is_empty())
        .collect()
}

/// VERIFIED (request 436): Retail, PTR and Forever add the taint line, Mists adds the position
/// of the Lua caller. ASSUMPTION: Wrath, Era and Anniversary use the Mists form.
pub(super) fn tainted_refusal(state: &LuaState, function: &str) -> LuaError {
    let message = format!("{function}(): Cannot create a forbidden frame from a tainted context.");
    if crate::xml::runtime().create_frame_taint {
        error_with_taint_if_tainted(state, &message)
    } else {
        runtime_error(with_caller_position(state, message))
    }
}

/// Mark the new frame before its templates run, so that their children inherit the marks. The
/// default children of the widget type exist already and take the lockdown state here.
pub(super) fn apply(state: &mut LuaState, frame_id: u64, scope: TemplateScope) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut_visual(frame_id) else {
        return Ok(());
    };
    frame.forbidden |= scope.forbidden;
    if !scope.full_lockdown {
        return Ok(());
    }
    frame.full_lockdown = true;
    for child_id in frame.children.clone() {
        if let Some(child) = sim.widgets.get_mut_visual(child_id) {
            child.full_lockdown = true;
        }
    }
    Ok(())
}
