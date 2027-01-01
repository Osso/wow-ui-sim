use super::service_requests::{HousingRequest, Reply, request_reply, send};
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::housing::owns_housing_expansion;
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_named_game_error,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(super) use sim_base::c_api::c_housing::plot_purchase::PlotDeal;
pub(super) use sim_base::c_api::c_housing::plot_purchase::PlotOffer;

/// VERIFIED: the stock purchase window reports an error for 0 and a purchase for other values.
const REFUSED: f64 = 0.0;
const ACCEPTED: f64 = 1.0;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_HousingNeighborhood")?;
    table_set_rust_fn_static(state, namespace, "TryPurchasePlot", purchase_plot)?;
    table_set_rust_fn_static(state, namespace, "TryMoveHouse", move_house)
}

/// INFERRED: the disabled settings of the client are the switch of the housing service.
fn refuse_without_service(state: &mut LuaState) -> LuaResult<bool> {
    if borrow_state(state)?.housing_service_enabled {
        return Ok(false);
    }
    dispatch_named_game_error(
        state,
        "LE_GAME_ERR_HOUSING_ACTION_UNAVAILABLE",
        "ERR_HOUSING_ACTION_UNAVAILABLE",
    )?;
    Ok(true)
}

fn offered_plot(state: &LuaState) -> LuaResult<Option<PlotOffer>> {
    let offer = borrow_state(state)?.housing.neighborhood.offered_plot();
    Ok(offer.filter(|offer| !offer.neighborhood_guid.is_empty()))
}

fn purchase_plot(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_without_service(state)? {
        return Ok(0);
    }
    let Some(offer) = offered_plot(state)? else {
        return Ok(0);
    };
    // VERIFIED: a value below 11 gives the result 0. INFERRED: it is the owned expansion.
    if !owns_housing_expansion(state)? {
        publish_result(state, REFUSED)?;
        return Ok(0);
    }
    if !borrow_state(state)?.player.present {
        return Ok(0);
    }
    send(
        state,
        HousingRequest::PurchasePlot(offer.neighborhood_guid.clone()),
    )?;
    let deal = PlotDeal {
        offer,
        moves: false,
    };
    request_reply(state, Reply::Plot(deal))
}

/// VERIFIED: the call needs a destination. INFERRED: the open cornerstone is the destination.
fn move_house(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_without_service(state)? {
        return Ok(0);
    }
    let Some(offer) = offered_plot(state)? else {
        return Ok(0);
    };
    let request = HousingRequest::MoveHouse {
        neighborhood: offer.neighborhood_guid.clone(),
        plot: offer.plot_id,
    };
    send(state, request)?;
    request_reply(state, Reply::Plot(PlotDeal { offer, moves: true }))
}

/// INFERRED: the service refuses a player without the money. The result comes before the close.
pub fn complete(state: &mut LuaState, deal: PlotDeal, accepted: bool) -> LuaResult<()> {
    let price = deal.price();
    let plot = deal.offer.plot_id;
    if !accepted || borrow_state(state)?.player.money < price {
        return publish_result(state, REFUSED);
    }
    deal.settle(&mut *borrow_state_mut(state)?);
    if price != 0 {
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    }
    publish_result(state, ACCEPTED)?;
    let still_open = borrow_state(state)?
        .housing
        .neighborhood
        .cornerstone_is_open(plot);
    if still_open {
        dispatch_event_now(state, "CLOSE_PLOT_CORNERSTONE", &[])?;
        borrow_state_mut(state)?
            .housing
            .neighborhood
            .close_cornerstone();
    }
    Ok(())
}

fn publish_result(state: &mut LuaState, result: f64) -> LuaResult<()> {
    dispatch_event_now(state, "PURCHASE_PLOT_RESULT", &[Val::Num(result)])
}
