//! Merchant cursor presentation (WM86). Held cursor content remains separate.
//!
//! All clients register `SetCursor` and `ResetCursor`. Forever's pinned
//! `Blizzard_UIPanels_Game/Mainline/MerchantFrame.lua:767` consumes
//! `ShowBuybackSellCursor`; no pinned Forever `Blizzard_APIDocumentationGenerated`
//! file declares that name, so the contract follows the Retail 12.1.5/70688
//! native evidence reused here. Forever-specific parity is INFERRED.
use crate::c_api::item_location::{ItemSlot, read_numeric_item_slot};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_api::state::ItemLocationData;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const POINT: u8 = 1;
const CAST: u8 = 2;
pub(crate) const BUY: u8 = 3;
const INTERACT: u8 = 5;
const INSPECT: u8 = 7;
pub(crate) const REPAIR: u8 = 17;
const PING: u8 = 38;
const UI_MOVE: u8 = 45;
const UI_RESIZE: u8 = 46;
/// The error members of the documented `Cursormode` (`CursorConstDocumentation.lua`) come one number later
/// on PTR and Forever, which have `GamepadInteractCursor`.
const ERROR_SHIFT: u8 = matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) as u8;
/// From a member to its error member.
pub(super) const ERROR_OFFSET: u8 = 46 + ERROR_SHIFT;
const CAST_ERROR: u8 = CAST + ERROR_OFFSET;
pub(crate) const UNABLE_BUY: u8 = BUY + ERROR_OFFSET;
/// The last member of `Cursormode`.
const CUSTOM: u8 = 91 + ERROR_SHIFT;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "SetCursor", set_cursor)?;
    LuaApiMut::register_function(lua, "ResetCursor", reset_cursor)?;
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        register_merchant_cursors(lua)?;
        register_item_hover(lua)?;
        LuaApiMut::register_function(lua, "SetCursorByMode", set_cursor_by_mode)?;
    }
    Ok(())
}

/// The cursors that the original merchant window of each client shows. Mists, Era and
/// Anniversary register them with their merchant globals, Wrath in its own table.
pub(crate) fn register_merchant_cursors(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "ShowBuybackSellCursor", show_buyback_sell_cursor)?;
    LuaApiMut::register_function(lua, "ShowRepairCursor", show_repair_cursor)?;
    LuaApiMut::register_function(lua, "HideRepairCursor", hide_repair_cursor)?;
    LuaApiMut::register_function(lua, "InRepairMode", in_repair_mode)
}

fn register_item_hover(lua: &mut rilua::Lua) -> LuaResult<()> {
    // GameCursorDocumentation.lua:14–16, 136–153 (Retail, PTR, Forever).
    LuaApiMut::register_function(lua, "SetCursorHoveredItem", set_hovered_item)?;
    LuaApiMut::register_function(lua, "ClearCursorHoveredItem", clear_hovered_item)?;
    LuaApiMut::register_function(lua, "SetCursorHoveredItemTradeItem", set_trade_hover)
}

fn set_hovered_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_numeric_item_slot(state, stack_val(state, 1))
        .ok_or_else(|| rilua::runtime_error("SetCursorHoveredItem: invalid ItemLocation"))?;
    // INFERRED: retain the reported location, not the held cursor payload.
    let location = match slot {
        ItemSlot::Equipment(slot) => ItemLocationData {
            equipment_slot_index: Some(slot),
            ..Default::default()
        },
        ItemSlot::Bag(bag, slot) => ItemLocationData {
            bag_id: Some(bag),
            slot_index: Some(slot),
            ..Default::default()
        },
    };
    borrow_state_mut(state)?.cursor_storage.hovered_item = Some(location);
    Ok(0)
}

fn clear_hovered_item(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.cursor_storage.hovered_item = None;
    Ok(0)
}

fn set_trade_hover(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.cursor_storage.hovering_trade_item = enabled;
    Ok(0)
}

fn presentation_allowed(state: &LuaState) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    Ok(!sim.cursor_storage.presentation_gate_a && !sim.cursor_storage.presentation_gate_b)
}

pub(crate) fn display(state: &mut LuaState, selector: u8) -> LuaResult<()> {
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
pub(crate) fn hide_targeting(state: &mut LuaState) -> LuaResult<()> {
    let is_shown = borrow_state(state)?.cursor_storage.presentation_display == CAST_ERROR;
    if is_shown {
        display(state, POINT)?;
    }
    Ok(())
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn display_vendor_hover(state: &mut LuaState) -> LuaResult<()> {
    if !presentation_allowed(state)?
        || borrow_state(state)?.cursor_storage.presentation_base != POINT
    {
        return Ok(());
    }
    // VERIFIED (R88h239): vendor hover uses selector 3.
    display(state, BUY)
}

pub(crate) fn show_buyback_sell_cursor(state: &mut LuaState) -> LuaResult<u32> {
    if !presentation_allowed(state)?
        || borrow_state(state)?.cursor_storage.presentation_base != POINT
    {
        return Ok(0);
    }
    let input = stack_val(state, 1);
    let number = match input {
        Val::Num(value) => Some(value),
        Val::Str(_) => val_to_string(state, input).and_then(|text| text.parse::<f64>().ok()),
        _ => None,
    }
    .filter(|number| number.is_finite())
    .ok_or_else(|| rilua::runtime_error("Usage: ShowBuybackSellCursor(index)"))?;
    let index = (number.trunc().rem_euclid(4294967296.0) as u32).wrapping_sub(1) as usize;
    let selector = {
        let sim = borrow_state(state)?;
        sim.merchant_buyback_items
            .get(index)
            .filter(|item| item.item_id != 0)
            .map(|item| {
                if sim.player.money.max(0) as u64 >= item.price {
                    BUY
                } else {
                    UNABLE_BUY
                }
            })
    };
    if let Some(selector) = selector {
        display(state, selector)?;
    }
    Ok(0)
}

pub(crate) fn show_repair_cursor(state: &mut LuaState) -> LuaResult<u32> {
    if !presentation_allowed(state)? {
        return Ok(0);
    }
    let can_repair = {
        let sim = borrow_state(state)?;
        sim.merchant_frame_open && sim.merchant_repair_capable
    };
    if can_repair {
        if !crate::c_api::cursor_return::return_then(state, cursor_model::clear)? {
            return Ok(0);
        }
        borrow_state_mut(state)?.cursor_storage.presentation_base = REPAIR;
        display(state, REPAIR)?;
    }
    Ok(0)
}

/// `HideRepairCursor()` (the repair button's second click): leaves repair mode
/// and returns the cursor to the pointer. INFERRED (R-ag10-14): outside repair
/// mode it changes nothing.
pub(crate) fn hide_repair_cursor(state: &mut LuaState) -> LuaResult<u32> {
    let repairing = borrow_state(state)?.cursor_storage.presentation_base == REPAIR;
    if repairing {
        borrow_state_mut(state)?.cursor_storage.presentation_base = POINT;
        display(state, POINT)?;
    }
    Ok(0)
}

pub(crate) fn in_repair_mode(state: &mut LuaState) -> LuaResult<u32> {
    let repair = borrow_state(state)?.cursor_storage.presentation_base == REPAIR;
    state.push(Val::Bool(repair));
    Ok(1)
}

/// `SetCursorByMode(mode)`: `Cursormode` has the same numbers as the display selectors.
/// INFERRED: true for each member, as `SetCursor` gives.
fn set_cursor_by_mode(state: &mut LuaState) -> LuaResult<u32> {
    let mode = u8::try_from(i32::from_stack(state, 1)?)
        .ok()
        .filter(|mode| *mode <= CUSTOM)
        .ok_or_else(|| rilua::runtime_error("SetCursorByMode: invalid Cursormode"))?;
    display(state, mode)?;
    state.push(Val::Bool(true));
    Ok(1)
}

pub(super) fn reset_cursor(state: &mut LuaState) -> LuaResult<u32> {
    let base = borrow_state(state)?.cursor_storage.presentation_base;
    display(state, base)?;
    Ok(0)
}

fn set_cursor(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    if value == Val::Nil {
        reset_cursor(state)?;
        state.push(Val::Bool(true));
        return Ok(1);
    }
    let name = match value {
        Val::Str(_) | Val::Num(_) => val_to_string(state, value),
        _ => None,
    }
    .ok_or_else(|| rilua::runtime_error("Usage: local result = SetCursor([name])"))?;
    let selector = match name.to_ascii_uppercase().as_str() {
        "POINT_CURSOR" => Some(POINT),
        "BUY_CURSOR" => Some(BUY),
        // INFERRED: the selector that WM86 gives an unaffordable buyback item.
        "BUY_ERROR_CURSOR" => Some(UNABLE_BUY),
        "INSPECT_CURSOR" => Some(INSPECT),
        "REPAIR_CURSOR" => Some(REPAIR),
        // INFERRED: the members of `Cursormode` with these names.
        "CAST_CURSOR" => Some(CAST),
        "CAST_ERROR_CURSOR" => Some(CAST_ERROR),
        "INTERACT_CURSOR" => Some(INTERACT),
        "UI_MOVE_CURSOR" => Some(UI_MOVE),
        "UI_RESIZE_CURSOR" => Some(UI_RESIZE),
        "PING_CURSOR" if ACTIVE.shares_retail_12_api() => Some(PING),
        "PING_ERROR_CURSOR" if ACTIVE.shares_retail_12_api() => Some(PING + ERROR_OFFSET),
        _ => None,
    };
    if let Some(selector) = selector {
        display(state, selector)?;
    } else if name.contains(['/', '\\']) {
        // UNKNOWN: whether a picture by path gives CURSOR_CHANGED, and the result for a path
        // without a file.
        borrow_state_mut(state)?.cursor_storage.presentation_custom = Some(name);
    }
    state.push(Val::Bool(true));
    Ok(1)
}
