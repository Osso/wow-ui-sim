//! Retail `C_Item.DropItemOnUnit` trade-slot branch (WM34-B, WM68).
//!
//! Staging a new trade, the special trade slot and the give branch have
//! UNKNOWN conditions; only a drop on the current trade target is modeled.

use super::cursor_slot_compatibility::cursor_owned_item;
use crate::c_api::cursor_hold;
use crate::c_api::item_location::ItemSlot;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Trade slots 1–6 are ordinary; slot 7 is the separate special slot.
const ORDINARY_TRADE_SLOTS: usize = 6;

pub(super) fn drop_item_on_unit(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let placed = place_in_trade_slot(&mut *borrow_state_mut(state)?, &unit);
    let Some((slot, source)) = placed else {
        return Ok(0);
    };
    dispatch_event_now(state, "TRADE_PLAYER_ITEM_CHANGED", &[Val::Num(slot as f64)])?;
    cursor_model::clear_and_announce(state)?;
    cursor_hold::publish_source(state, source)?;
    Ok(0)
}

/// Store the owned cursor item in the first free ordinary slot (INFERRED order)
/// and return its one-based slot and the inventory slot that it left. A full trade
/// retains the cursor.
fn place_in_trade_slot(sim: &mut SimState, unit: &str) -> Option<(usize, Option<ItemSlot>)> {
    cursor_owned_item(sim)?;
    let unit_guid = existing_guid_for_unit(sim, unit)?;
    let trade = sim.active_trade.as_ref()?;
    if trade.target_guid.as_ref()? != &unit_guid {
        return None;
    }
    let slots = &trade.player_slots;
    let index = slots[..ORDINARY_TRADE_SLOTS]
        .iter()
        .position(|&slot_item| slot_item == 0)?;
    let source = crate::lua_api::globals::trade_verbs::stage_cursor_offer(sim, index)?;
    Some((index + 1, source))
}
