//! `PickupMerchantItem` of Wrath, Mists, Era and Anniversary.
//!
//! Consumer: the item buttons and the window of the original `MerchantFrame`.

use super::cursor_model;
use super::merchant_purchases::{offer, sell_cursor_item};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::{CursorInfo, CursorItemOrigin};
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// A held bag item is sold. Otherwise an offer goes on the cursor, and index 0
/// (a drop on the merchant window) clears a held offer.
pub(crate) fn pickup_merchant_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<i64>::from_stack(state, 1)?.unwrap_or(0);
    if holds_bag_item(&*borrow_state(state)?) {
        return sell_cursor_item(state);
    }
    let item_id = offer(&*borrow_state(state)?, index).map(|(_, item_id, _)| item_id);
    let Some((item_id, row)) = item_id.zip(u32::try_from(index).ok()) else {
        cursor_model::clear_merchant(state)?;
        return Ok(0);
    };
    let cursor = CursorInfo::Item {
        owned_identity: None,
        item_id,
        stack_count: 1,
        origin: CursorItemOrigin::Merchant { index: row },
        applied_transmog: None,
    };
    cursor_model::place_merchant(state, cursor)?;
    Ok(0)
}

fn holds_bag_item(sim: &SimState) -> bool {
    matches!(
        sim.cursor_item,
        Some(CursorInfo::Item {
            origin: CursorItemOrigin::Bag { .. },
            ..
        })
    )
}
