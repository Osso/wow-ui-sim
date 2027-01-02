//! Merchant cursor presentation (WM86). Held cursor content remains separate.
//!
//! All clients register `SetCursor` and `ResetCursor`. Forever's pinned
//! `Blizzard_UIPanels_Game/Mainline/MerchantFrame.lua:767` consumes
//! `ShowBuybackSellCursor`; no pinned Forever `Blizzard_APIDocumentationGenerated`
//! file declares that name, so the contract follows the Retail 12.1.5/70688
//! native evidence reused here. Forever-specific parity is INFERRED.
use crate::c_api::item_location::{ItemSlot, read_numeric_item_slot};
use crate::lua_api::globals::real::{cursor_model, cursor_picture};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_api::state::ItemLocationData;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub(crate) use sim_base::lua_api::globals::real::cursor_presentation::BUY;
pub(super) use sim_base::lua_api::globals::real::cursor_presentation::CUSTOM;
pub(super) use sim_base::lua_api::globals::real::cursor_presentation::ERROR_OFFSET;
use sim_base::lua_api::globals::real::cursor_presentation::POINT;
pub(crate) use sim_base::lua_api::globals::real::cursor_presentation::REPAIR;
pub(crate) use sim_base::lua_api::globals::real::cursor_presentation::UNABLE_BUY;
pub(crate) use sim_base::lua_api::globals::real::cursor_presentation::display;
pub(crate) use sim_base::lua_api::globals::real::cursor_presentation::hide_repair_cursor;
use sim_base::lua_api::globals::real::cursor_presentation::presentation_allowed;
pub(super) use sim_base::lua_api::globals::real::cursor_presentation::reset_cursor;
use sim_base::lua_api::globals::real::usage_errors::{plain_usage_error, usage_error};

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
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
pub fn register_merchant_cursors(lua: &mut rilua::Lua) -> LuaResult<()> {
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

pub fn show_buyback_sell_cursor(state: &mut LuaState) -> LuaResult<u32> {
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
    .ok_or_else(|| plain_usage_error(state, "Usage: ShowBuybackSellCursor(index)"))?;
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

pub fn show_repair_cursor(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn in_repair_mode(state: &mut LuaState) -> LuaResult<u32> {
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
    .ok_or_else(|| usage_error(state, 1, "Usage: local result = SetCursor([name])"))?;
    match cursor_picture::selector_by_name(&name) {
        Some(selector) => display(state, selector)?,
        // Any other text is the file of a picture. UNKNOWN: whether it gives CURSOR_CHANGED.
        None => {
            let mut sim = borrow_state_mut(state)?;
            sim.cursor_storage.presentation_custom = Some(name);
            sim.cursor_storage.presentation_display = CUSTOM;
        }
    }
    state.push(Val::Bool(true));
    Ok(1)
}
