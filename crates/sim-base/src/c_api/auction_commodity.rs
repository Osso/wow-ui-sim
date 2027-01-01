use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::timer_layout::defer_rust_event;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn queue_results_received(state: &mut LuaState, item_id: i32) -> LuaResult<()> {
    let should_queue = {
        let sim = borrow_state(state)?;
        !sim.auction_commodity_reply_queued && sim.auction_commodity_searches.contains_key(&item_id)
    };
    if should_queue {
        defer_rust_event(
            state,
            publish_results_received,
            "C_AuctionHouse.CommodityResultsReady",
        )?;
        borrow_state_mut(state)?.auction_commodity_reply_queued = true;
    }
    Ok(())
}

fn publish_results_received(state: &mut LuaState) -> LuaResult<u32> {
    let result = dispatch_event_now(state, "COMMODITY_SEARCH_RESULTS_RECEIVED", &[]);
    borrow_state_mut(state)?.auction_commodity_reply_queued = false;
    result?;
    Ok(0)
}
