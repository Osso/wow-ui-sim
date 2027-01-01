//! Wrath trade window: money entry, acceptance, settlement and the partner's side.
//!
//! Consumers: Wrath `TradeFrame.lua`, `TradeFrame.xml`, `MoneyFrame.lua`.
//! The partner has no client here, so `A_Admin` supplies its offer and acceptance.
//! Server replies wait in the event queue behind `TRADE_SHOW`, so their order is right.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_items::lua_api::globals::real::wrath_trade::accept_trade;
use sim_items::lua_api::globals::real::wrath_trade::offered_money;
pub(crate) use sim_items::lua_api::globals::real::wrath_trade::register_admin;

/// `SetTradeMoney(copper)`. `MoneyInputFrame` reads the offer back on the event,
/// so an unchanged value fires none.
pub(crate) fn set_trade_money(state: &mut LuaState) -> LuaResult<u32> {
    let before = offered_money(state)?;
    crate::lua_api::globals::trade_verbs::set_trade_currency(state)?;
    if offered_money(state)? != before {
        dispatch_event_now(state, "PLAYER_TRADE_MONEY", &[])?;
    }
    Ok(0)
}
