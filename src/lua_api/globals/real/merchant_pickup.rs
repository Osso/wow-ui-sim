//! `PickupMerchantItem` of all clients.
//!
//! Consumer: the item buttons and the window of the original `MerchantFrame`. The rules are
//! VERIFIED (answer 130) for Retail 70688 and Mists 70631, and INFERRED for the other clients.

use super::cursor_model;
use super::merchant_purchases::{can_request_sale, held_offer, offer, sell_cursor_item};
use crate::c_api::cursor_hold;
use crate::c_api::item_spell::container_item_link;
use crate::c_api::item_spell::item_equip::{identity_at, is_tradeable_bound_item};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::{CursorInfo, CursorItemOrigin};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// An own item on the cursor is sold, before the index is read. Otherwise the offer goes on
/// the cursor. No offer, or an offer of the item that is already held, clears the cursor.
pub(crate) fn pickup_merchant_item(state: &mut LuaState) -> LuaResult<u32> {
    if holds_own_item(&*borrow_state(state)?) {
        let link = trade_timer_link(&*borrow_state(state)?);
        let Some(link) = link else {
            return sell_cursor_item(state);
        };
        let link = create_string(state, &link);
        dispatch_event_now(state, "MERCHANT_CONFIRM_TRADE_TIMER_REMOVAL", &[link])?;
        return Ok(0);
    }
    let index = read_index(state)?;
    let picked = {
        let sim = borrow_state(state)?;
        let held = held_offer(&sim).map(|(_, item_id)| item_id);
        offer(&sim, i64::from(index))
            .map(|(_, item_id, _)| item_id)
            .filter(|&item_id| item_id != 0 && held != Some(item_id))
    };
    let Some(item_id) = picked else {
        crate::c_api::cursor_return::return_then(state, cursor_model::clear)?;
        return Ok(0);
    };
    let cursor = CursorInfo::Item {
        owned_identity: None,
        item_id,
        stack_count: 1,
        origin: CursorItemOrigin::Merchant {
            index: index as u32,
        },
        applied_transmog: None,
    };
    cursor_model::place(state, cursor)?;
    Ok(0)
}

/// VERIFIED (R37, PTR): a fraction is truncated, and an argument that is no number is no index.
fn read_index(state: &LuaState) -> LuaResult<i32> {
    let Val::Num(number) = stack_val(state, 1) else {
        return Ok(0);
    };
    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&number) {
        return Err(rilua::runtime_error(format!(
            "integer overflow attempting to store {number:.6}"
        )));
    }
    Ok(number.trunc() as i32)
}

/// The link of a held bound item with trade time left. VERIFIED (answer 260, Retail and Mists): it
/// stays held and nothing is sent; `SellCursorItem` does not ask. UNKNOWN: the player list that
/// Retail also reads. The Wrath interface code does not have the event.
fn trade_timer_link(sim: &SimState) -> Option<String> {
    if ACTIVE == ClientProfile::Wrath || !can_request_sale(sim) {
        return None;
    }
    let identity = identity_at(sim, cursor_hold::held_slot(sim)?)?;
    let inputs = sim.item_equip.inputs.get(&identity)?;
    is_tradeable_bound_item(inputs).then_some(())?;
    container_item_link(sim, &cursor_hold::held_item(sim)?)
}

fn holds_own_item(sim: &SimState) -> bool {
    matches!(
        sim.cursor_item,
        Some(CursorInfo::Item {
            origin: CursorItemOrigin::Bag { .. } | CursorItemOrigin::Equipped { .. },
            ..
        })
    )
}
