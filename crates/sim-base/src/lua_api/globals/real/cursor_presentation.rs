use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

pub const POINT: u8 = 1;
const CAST: u8 = 2;
pub const BUY: u8 = 3;
pub const REPAIR: u8 = 17;
/// The error members of the documented `Cursormode` (`CursorConstDocumentation.lua`) come one number later
/// on PTR and Forever, which have `GamepadInteractCursor`.
const ERROR_SHIFT: u8 = matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) as u8;
/// From a member to its error member.
pub const ERROR_OFFSET: u8 = 46 + ERROR_SHIFT;
const CAST_ERROR: u8 = CAST + ERROR_OFFSET;
pub const UNABLE_BUY: u8 = BUY + ERROR_OFFSET;
/// The last member of `Cursormode`.
pub const CUSTOM: u8 = 91 + ERROR_SHIFT;

pub fn presentation_allowed(state: &LuaState) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    Ok(!sim.cursor_storage.presentation_gate_a && !sim.cursor_storage.presentation_gate_b)
}

pub fn display(state: &mut LuaState, selector: u8) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let cursor = &mut sim.cursor_storage;
        if selector == CUSTOM {
            return Ok(());
        }
        cursor.presentation_custom = None;
        if cursor.presentation_display == selector {
            return Ok(());
        }
        cursor.presentation_display = selector;
    }
    let mode = cursor_model::current_mode(state)?;
    let (empty, id) = {
        let sim = borrow_state(state)?;
        (sim.cursor_item.is_none(), sim.cursor_storage.stored_item_id)
    };
    // VERIFIED (clean room 539): a change of the picture gives the held type two times. INFERRED: the
    // native refresh and notification flags are on in the game.
    let args = [
        Val::Bool(empty),
        Val::Num(f64::from(mode)),
        Val::Num(f64::from(mode)),
        Val::Num(f64::from(id)),
    ];
    // EMULATED: use existing simulator dispatch; native listener timing and re-entry are unknown.
    dispatch_event_now(state, "CURSOR_CHANGED", &args)
}

/// A cast starts to wait for its unit.
pub(crate) fn show_targeting(state: &mut LuaState) -> LuaResult<()> {
    display(state, CAST_ERROR)
}

/// The cast that waited for its unit has ended.
pub fn hide_targeting(state: &mut LuaState) -> LuaResult<()> {
    let is_shown = borrow_state(state)?.cursor_storage.presentation_display == CAST_ERROR;
    if is_shown {
        display(state, POINT)?;
    }
    Ok(())
}

#[cfg(not(feature = "client-wrath"))]
pub fn display_vendor_hover(state: &mut LuaState) -> LuaResult<()> {
    if !presentation_allowed(state)?
        || borrow_state(state)?.cursor_storage.presentation_base != POINT
    {
        return Ok(());
    }
    // VERIFIED (R88h239): vendor hover uses selector 3.
    display(state, BUY)
}

/// `HideRepairCursor()` (the repair button's second click): leaves repair mode
/// and returns the cursor to the pointer. INFERRED (R-ag10-14): outside repair
/// mode it changes nothing.
pub fn hide_repair_cursor(state: &mut LuaState) -> LuaResult<u32> {
    let repairing = borrow_state(state)?.cursor_storage.presentation_base == REPAIR;
    if repairing {
        borrow_state_mut(state)?.cursor_storage.presentation_base = POINT;
        display(state, POINT)?;
    }
    Ok(0)
}

pub fn reset_cursor(state: &mut LuaState) -> LuaResult<u32> {
    let base = borrow_state(state)?.cursor_storage.presentation_base;
    display(state, base)?;
    Ok(0)
}
