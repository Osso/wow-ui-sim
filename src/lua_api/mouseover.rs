//! The `mouseover` unit: the unit of the protected frame under the pointer
//! (`docs/specs/mouseover-unit.md`). A scan asks the vendor
//! `SecureButton_GetModifiedUnit` for the unit of the frame and keeps the answer.

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::env::WowLuaEnv;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, frame_ref, val_to_string,
};
use crate::lua_api::script_helpers::call_error_handler_state;
use crate::lua_api::sim_substates::ModifierKeys;
use crate::lua_api::state::SimState;

/// What the last scan read and found.
#[derive(Debug, Default)]
pub(crate) struct MouseoverState {
    /// The unit token of the frame under the pointer. It can name a unit that does not exist.
    unit: Option<String>,
    /// The GUID of that unit; a change of it is a change of the mouseover unit.
    guid: Option<String>,
    scanned: ScanInputs,
    attributes_changed: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct ScanInputs {
    focus: Option<u64>,
    focus_visible: bool,
    modifiers: ModifierKeys,
}

impl MouseoverState {
    pub(crate) fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }

    /// A frame attribute changed: the next tick scans again.
    pub(crate) fn note_attribute_change(&mut self) {
        self.attributes_changed = true;
    }
}

impl WowLuaEnv {
    /// Scan after a pointer movement. Call it after `OnLeave` and `OnEnter`.
    pub fn update_mouseover_unit(&self) -> crate::Result<()> {
        scan(self.rilua_mut().state_mut())?;
        Ok(())
    }
}

/// Read the unit under the pointer now and publish a change.
pub(crate) fn scan(state: &mut LuaState) -> LuaResult<()> {
    let inputs = scan_inputs(&*borrow_state(state)?);
    let unit = focus_unit(state, inputs)?;
    publish(state, inputs, unit)
}

/// The scan of a tick, which runs only after a change of what a scan reads.
pub(crate) fn scan_if_changed(state: &mut LuaState) -> LuaResult<()> {
    let stale = is_stale(&*borrow_state(state)?);
    if stale {
        scan(state)?;
    }
    Ok(())
}

fn scan_inputs(sim: &SimState) -> ScanInputs {
    let focus = sim.hovered_frame;
    ScanInputs {
        focus,
        focus_visible: focus.is_some_and(|id| sim.widgets.is_ancestor_visible(id)),
        modifiers: sim.modifier_keys,
    }
}

fn is_stale(sim: &SimState) -> bool {
    let last = &sim.mouseover;
    last.attributes_changed
        || last.scanned != scan_inputs(sim)
        || last.guid != guid_of(sim, last.unit())
}

fn guid_of(sim: &SimState, unit: Option<&str>) -> Option<String> {
    existing_guid_for_unit(sim, unit?)
}

/// Only a visible, protected frame has a unit.
fn focus_unit(state: &mut LuaState, inputs: ScanInputs) -> LuaResult<Option<String>> {
    let Some(id) = inputs.focus.filter(|_| inputs.focus_visible) else {
        return Ok(None);
    };
    let protected = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.is_protected);
    if !protected {
        return Ok(None);
    }
    let unit = vendor_modified_unit(state, id)?;
    // The unit under the pointer cannot be named by itself.
    Ok(unit.filter(|unit| !unit.eq_ignore_ascii_case("mouseover")))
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

/// Store the answer of a scan, then send the event of a change.
fn publish(state: &mut LuaState, inputs: ScanInputs, unit: Option<String>) -> LuaResult<()> {
    let (before, after) = {
        let mut sim = borrow_state_mut(state)?;
        let after = guid_of(&sim, unit.as_deref());
        let before = std::mem::replace(&mut sim.mouseover.guid, after.clone());
        sim.mouseover.unit = unit;
        sim.mouseover.scanned = inputs;
        sim.mouseover.attributes_changed = false;
        (before, after)
    };
    if before == after {
        Ok(())
    } else if after.is_some() {
        dispatch_event_now(state, "UPDATE_MOUSEOVER_UNIT", &[])
    } else {
        announce_no_unit(state)
    }
}

/// The unit under the pointer is gone, and the state already says so.
/// VERIFIED for Mists. INFERRED for the other clients.
fn announce_no_unit(state: &mut LuaState) -> LuaResult<()> {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => {
            // `Enum.WorldCursorAnchorType.None`; the native argument is unknown.
            dispatch_event_now(state, "WORLD_CURSOR_TOOLTIP_UPDATE", &[Val::Num(0.0)])
        }
        ClientProfile::Mists
        | ClientProfile::Era
        | ClientProfile::Anniversary
        | ClientProfile::Wrath => dispatch_event_now(state, "UPDATE_MOUSEOVER_UNIT", &[]),
    }
}
