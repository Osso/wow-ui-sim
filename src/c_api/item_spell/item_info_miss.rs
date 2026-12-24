//! The miss path of `GetItemInfo`: `GET_ITEM_INFO_RECEIVED(itemID, false)`.
//!
//! VERIFIED on Mists and Retail (clean room answer 113, item 14): a failed lookup sends `false`, a
//! known missing item sends no event, and `ITEM_DATA_LOAD_RESULT` belongs to the explicit request.
//! INFERRED: the lookup of an ID without an `ItemSparse` row fails, and the other clients agree.
//! UNKNOWN: how long the client remembers a missing item; here it is the whole session.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::timer_layout::defer_rust_event;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Original panels query the item again for each event, so a second event would never end.
/// UNKNOWN on Wrath: no file of its FrameXML names the event.
pub(super) fn report_once(state: &mut LuaState, item_id: u32) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    {
        let mut sim = borrow_state_mut(state)?;
        if !sim.missing_items.insert(item_id) {
            return Ok(());
        }
        sim.missing_item_replies.push(item_id);
    }
    defer_rust_event(state, send_replies, "GET_ITEM_INFO_RECEIVED")?;
    Ok(())
}

fn send_replies(state: &mut LuaState) -> LuaResult<u32> {
    let replies = std::mem::take(&mut borrow_state_mut(state)?.missing_item_replies);
    for item_id in replies {
        let payload = [Val::Num(f64::from(item_id)), Val::Bool(false)];
        dispatch_event_now(state, "GET_ITEM_INFO_RECEIVED", &payload)?;
    }
    Ok(0)
}
