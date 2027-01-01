//! The pointer focus and the `mouseover` unit: the unit of the explicitly protected
//! frame under the pointer (`docs/specs/mouseover-unit.md`). A scan asks the vendor
//! `SecureButton_GetModifiedUnit` for the unit of the frame and keeps the answer.

use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::mouseover::MouseoverState;
pub(crate) use sim_base::lua_api::mouseover::leave_hidden_focus;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, frame_ref, val_to_string,
};
use crate::lua_api::script_helpers::call_error_handler_state;
use crate::lua_api::state::SimState;

/// The pointer work of a tick. The unit is read again while an explicitly protected
/// frame is under the pointer, and once more to clear a stored unit.
pub fn tick(state: &mut LuaState) -> LuaResult<()> {
    leave_hidden_focus(state)?;
    let needed = {
        let sim = borrow_state(state)?;
        sim.mouseover.unit.is_some() || eligible_focus(&sim).is_some()
    };
    if needed {
        scan(state)?;
    }
    Ok(())
}

/// Read the unit under the pointer now and publish a change.
pub fn scan(state: &mut LuaState) -> LuaResult<()> {
    let focus = eligible_focus(&*borrow_state(state)?);
    let unit = match focus {
        Some(id) => vendor_modified_unit(state, id)?,
        None => None,
    };
    // The unit under the pointer cannot be named by itself.
    publish(
        state,
        unit.filter(|unit| !unit.eq_ignore_ascii_case("mouseover")),
    )
}

/// The visible, explicitly protected frame under the pointer. `is_protected` is the
/// explicit bit, the second result of `IsProtected`.
fn eligible_focus(sim: &SimState) -> Option<u64> {
    sim.hovered_frame.filter(|&id| {
        sim.widgets.is_ancestor_visible(id)
            && sim.widgets.get(id).is_some_and(|frame| frame.is_protected)
    })
}

/// `SecureButton_GetModifiedUnit(frame)`. Without the vendor UI there is no such function.
fn vendor_modified_unit(state: &mut LuaState, id: u64) -> LuaResult<Option<String>> {
    let function = LuaApiMut::get_global_val(state, "SecureButton_GetModifiedUnit");
    if !matches!(function, Val::Function(_)) {
        return Ok(None);
    }
    let frame = frame_ref(state, id)?;
    let taints = crate::lua_api::taint::clear_active_stack_taint(state);
    let result = call_function_state(state, function, &[frame]);
    crate::lua_api::taint::restore_active_stack_taint(state, taints);
    match result {
        Ok(unit) => Ok(val_to_string(state, unit)),
        Err(error) => {
            call_error_handler_state(state, &error.to_string());
            Ok(None)
        }
    }
}

/// Send the events of a change of the unit and store the answer of a scan.
fn publish(state: &mut LuaState, unit: Option<String>) -> LuaResult<()> {
    let (before, after) = {
        let sim = borrow_state(state)?;
        let after = unit
            .as_deref()
            .and_then(|unit| existing_guid_for_unit(&sim, unit));
        (sim.mouseover.guid.clone(), after)
    };
    if before == after {
        return store(state, unit, after);
    }
    if before.is_some() {
        announce_old_unit_gone(state)?;
    }
    let found = after.is_some();
    store(state, unit, after)?;
    if found {
        dispatch_event_now(state, "UPDATE_MOUSEOVER_UNIT", &[])?;
    }
    Ok(())
}

fn store(state: &mut LuaState, unit: Option<String>, guid: Option<String>) -> LuaResult<()> {
    *borrow_state_mut(state)?.mouseover = MouseoverState { unit, guid };
    Ok(())
}

/// Retail sends the clear event while `mouseover` still is the old unit. Mists clears
/// the unit first. VERIFIED for Retail and Mists. INFERRED: PTR and Forever follow
/// Retail; Era, Anniversary and Wrath follow Mists.
fn announce_old_unit_gone(state: &mut LuaState) -> LuaResult<()> {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => {
            // The argument is the number 0, `Enum.WorldCursorAnchorType.None`.
            dispatch_event_now(state, "WORLD_CURSOR_TOOLTIP_UPDATE", &[Val::Num(0.0)])
        }
        ClientProfile::Mists
        | ClientProfile::Era
        | ClientProfile::Anniversary
        | ClientProfile::Wrath => {
            store(state, None, None)?;
            dispatch_event_now(state, "UPDATE_MOUSEOVER_UNIT", &[])
        }
    }
}
