//! `CreateFrame` with templates that a `ScopedModifier` marks.
//! See docs/specs/forbidden-template-scope.md.
use super::template_use::refuse_template_in_use;
use crate::lua_api::globals::real::source_location::with_caller_position;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::taint::runtime_error_with_taint;
use crate::widget::ForbiddenCreation;
use crate::xml::{
    TemplateScope, get_template_scope, has_child_object_template, missing_template_warnings,
};
use rilua::vm::state::LuaState;
use rilua::{LuaError, LuaResult, runtime_error};

/// Combine the marks of the templates that a Lua call names. The first name that fails gives the
/// error; for each name the order is: not found, recursive, tainted caller of a marked template.
/// VERIFIED (request 436), also that the templates that these inherit do not count.
/// An XML frame has the marks of its own scope only (request 85, INFERRED).
/// The text of an unknown name has the whole list. VERIFIED (answer 682) on Retail and Forever.
pub fn requested_scope(
    state: &LuaState,
    function: &str,
    template_list: &mut Option<String>,
) -> LuaResult<TemplateScope> {
    let mut combined = TemplateScope::default();
    let called_from_lua = borrow_state(state)?.suppress_runtime_on_load_depth == 0;
    let Some(inherits) = template_list.take_if(|_| called_from_lua) else {
        return Ok(combined);
    };
    let names = template_names(&inherits);
    let secure = rilua::api::state_is_secure(state);
    for name in &names {
        // UNKNOWN on the other clients, where the name is ignored.
        if crate::xml::runtime().create_frame_taint && !has_child_object_template(name) {
            let message = format!("{function}(): Couldn't find inherited node '{inherits}'");
            return Err(creation_error(state, message));
        }
        refuse_template_in_use(state, function, name)?;
        let scope = get_template_scope(name).unwrap_or_default();
        if !secure && (scope.forbidden || scope.full_lockdown) {
            return Err(tainted_refusal(state, function));
        }
        combined.forbidden |= scope.forbidden;
        combined.full_lockdown |= scope.full_lockdown;
        combined.add_to_secure_env |= scope.add_to_secure_env;
        combined.hide_from_global_env |= scope.hide_from_global_env;
    }
    // The template chain splits at commas only.
    *template_list = Some(names.join(", "));
    Ok(combined)
}

/// Warn about the unknown names that the list of a new frame reaches. The frame stays.
pub fn warn_missing_templates(state: &mut LuaState, inherits: Option<&str>, prefix: Option<&str>) {
    let Some(inherits) = inherits.filter(|_| crate::xml::runtime().create_frame_taint) else {
        return;
    };
    for warning in missing_template_warnings(inherits, prefix) {
        crate::lua_api::warnings::queue_operation_warning_state(state, warning);
    }
}

/// The client splits the list at spaces and commas. VERIFIED (request 436).
fn template_names(names: &str) -> Vec<&str> {
    names
        .split([' ', ','])
        .filter(|name| !name.is_empty())
        .collect()
}

pub fn tainted_refusal(state: &LuaState, function: &str) -> LuaError {
    let message = format!("{function}(): Cannot create a forbidden frame from a tainted context.");
    creation_error(state, message)
}

/// VERIFIED (request 436): Retail, PTR and Forever add the taint line, Mists adds the position
/// of the Lua caller. ASSUMPTION: Wrath, Era and Anniversary use the Mists form.
pub(super) fn creation_error(state: &LuaState, message: String) -> LuaError {
    if crate::xml::runtime().create_frame_taint {
        runtime_error_with_taint(state, &message)
    } else {
        runtime_error(with_caller_position(state, message))
    }
}

/// Create a frame and apply its templates. When it is `forbidden`, every object that is created
/// until the end is forbidden too, also one that a handler creates with another parent.
/// INFERRED (answer 435). ASSUMPTION: an XML scope of a template does not end the state.
pub fn with_forbidden_creation<T>(
    state: &mut LuaState,
    forbidden: bool,
    create: impl FnOnce(&mut LuaState) -> LuaResult<T>,
) -> LuaResult<T> {
    let outer = borrow_state(state)?.widgets.forbidden_creation;
    if !forbidden || outer.is_some() {
        return create(state);
    }
    borrow_state_mut(state)?.widgets.forbidden_creation = Some(ForbiddenCreation::LuaCall);
    let result = create(state);
    borrow_state_mut(state)?.widgets.forbidden_creation = None;
    result
}

/// Create a frame whose templates have the name marks of their scope: where its global name goes.
/// INFERRED: like `forbidden`, the marks count until the frame is complete, also for the named
/// children of the template.
pub fn with_name_marks<T>(
    state: &mut LuaState,
    scope: TemplateScope,
    create: impl FnOnce(&mut LuaState) -> LuaResult<T>,
) -> LuaResult<T> {
    let (outer_secure, outer_hidden) = {
        let mut sim = borrow_state_mut(state)?;
        let outer = (
            sim.loading_add_to_secure_env,
            sim.loading_hide_from_global_env,
        );
        sim.loading_add_to_secure_env |= scope.add_to_secure_env;
        sim.loading_hide_from_global_env |= scope.hide_from_global_env;
        outer
    };
    let result = create(state);
    let mut sim = borrow_state_mut(state)?;
    sim.loading_add_to_secure_env = outer_secure;
    sim.loading_hide_from_global_env = outer_hidden;
    drop(sim);
    result
}

/// Lock the new frame before its templates run, so that their children inherit the state. The
/// default children of the widget type exist already and take it here.
pub fn apply_full_lockdown(
    state: &mut LuaState,
    frame_id: u64,
    scope: TemplateScope,
) -> LuaResult<()> {
    if !scope.full_lockdown {
        return Ok(());
    }
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut_visual(frame_id) else {
        return Ok(());
    };
    frame.full_lockdown = true;
    for child_id in frame.children.clone() {
        if let Some(child) = sim.widgets.get_mut_visual(child_id) {
            child.full_lockdown = true;
        }
    }
    Ok(())
}
