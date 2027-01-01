use crate::event::{Event, EventArg};
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::CursorInfo;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_inventory::BagItem;

/// Queue a server reply. `client_events` delivers it at the next timer pass.
pub fn push_event(state: &mut LuaState, name: &str) -> LuaResult<()> {
    borrow_state_mut(state)?.events.push_simple(name);
    Ok(())
}

pub fn push_accept_update(state: &mut LuaState, player: bool, target: bool) -> LuaResult<()> {
    borrow_state_mut(state)?.events.push(Event {
        name: "TRADE_ACCEPT_UPDATE".to_owned(),
        args: vec![
            EventArg::Number(f64::from(u8::from(player))),
            EventArg::Number(f64::from(u8::from(target))),
        ],
    });
    Ok(())
}

/// The source stack with its split part back, if both belong together.
pub fn rejoin_split_stack(
    sim: &SimState,
    original: &BagItem,
    offered: &BagItem,
) -> Option<BagItem> {
    if offered.owned_identity.is_some()
        || original.item_id != offered.item_id
        || original.hyperlink != offered.hyperlink
        || original.applied_transmog != offered.applied_transmog
        || original.durability != offered.durability
    {
        return None;
    }
    let count = original.stack_count.checked_add(offered.stack_count)?;
    let maximum = sim.item_info(original.item_id)?.stackable;
    if u32::try_from(count).ok()? > maximum {
        return None;
    }
    Some(BagItem {
        stack_count: count,
        ..original.clone()
    })
}

// INFERRED (R88h210): Retail TradeFrame validates the whole offer against
// GetMoney() - GetCursorMoney(). Include custody without crediting the wallet.
pub fn retail_trade_money_reservations(sim: &SimState) -> f64 {
    use crate::client_profile::ACTIVE;
    if !ACTIVE.uses_retail_model() {
        return 0.0;
    }
    let Some(trade) = &sim.active_trade else {
        return 0.0;
    };
    let cursor = match sim.cursor_item {
        Some(CursorInfo::Money { copper }) => copper,
        _ => 0,
    };
    trade.deposited_money as f64 + cursor as f64
}
