//! The pointer focus and the `mouseover` unit: the unit of the explicitly protected
//! frame under the pointer (`docs/specs/mouseover-unit.md`). A scan asks the vendor
//! `SecureButton_GetModifiedUnit` for the unit of the frame and keeps the answer.

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::env::WowLuaEnv;
use crate::lua_api::env_events::fire_script_handler_state;
use crate::lua_api::frame::methods::button_anchor_hierarchy::refresh_button_font;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, frame_ref, val_to_string,
};
use crate::lua_api::script_helpers::call_error_handler_state;
use crate::lua_api::state::SimState;

/// The answer of the last scan.
#[derive(Debug, Default)]
pub(crate) struct MouseoverState {
    /// The unit token of the frame under the pointer. It can name a unit that does not exist.
    unit: Option<String>,
    /// The GUID of that unit; a change of it is a change of the mouseover unit.
    guid: Option<String>,
}

impl MouseoverState {
    pub(crate) fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }
}

impl WowLuaEnv {
    /// Scan after a pointer movement. Call it after `OnLeave` and `OnEnter`.
    pub fn update_mouseover_unit(&self) -> crate::Result<()> {
        scan(self.rilua_mut().state_mut())?;
        Ok(())
    }
}

/// A frame that is no longer visible leaves the pointer focus at once, with
/// `OnLeave(false)`. Call it before the `OnHide` handlers. Only the next hit test
/// gives the focus to another frame.
pub(crate) fn leave_hidden_focus(state: &mut LuaState) -> LuaResult<()> {
    let taken = take_hidden_focus(&mut *borrow_state_mut(state)?);
    let Some((id, motion_scripts)) = taken else {
        return Ok(());
    };
    refresh_button_font(state, id)?;
    if motion_scripts {
        fire_script_handler_state(state, id, "OnLeave", vec![Val::Bool(false)])
            .map_err(|error| runtime_error(error.to_string()))?;
    }
    Ok(())
}

fn take_hidden_focus(sim: &mut SimState) -> Option<(u64, bool)> {
    let id = sim
        .hovered_frame
        .filter(|&id| !sim.widgets.is_ancestor_visible(id))?;
    sim.hovered_frame = None;
    let frame = sim.widgets.get(id)?;
    Some((id, frame.allows_motion_scripts()))
}

/// The pointer work of a tick. The unit is read again while an explicitly protected
/// frame is under the pointer, and once more to clear a stored unit.
pub(crate) fn tick(state: &mut LuaState) -> LuaResult<()> {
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
pub(crate) fn scan(state: &mut LuaState) -> LuaResult<()> {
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
