//! Purchase of the plot of the open cornerstone, and move of the house to it.
//!
//! Evidence: clean-room answer 576. The calls send a request and change nothing; the reply
//! changes the owned houses, the plots and the money.

use super::current_house::HouseInfo;
use super::service_requests::{HousingRequest, Reply, request_reply, send};
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::SimState;
use crate::lua_api::globals::housing::owns_housing_expansion;
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_named_game_error,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// VERIFIED: the stock purchase window reports an error for 0 and a purchase for other values.
const REFUSED: f64 = 0.0;
const ACCEPTED: f64 = 1.0;

/// The plot of a cornerstone as its window offers it.
#[derive(Clone, Debug)]
pub(super) struct PlotOffer {
    pub neighborhood_guid: String,
    pub plot_id: i32,
    /// The house as it stands on the plot after the purchase.
    pub house: HouseInfo,
    pub purchase_price: f64,
    /// Negative when the player gets money back.
    pub move_price: f64,
    /// The name of the house that a move brings to the plot.
    pub previous_house: String,
}

#[derive(Clone, Debug)]
pub(super) struct PlotDeal {
    offer: PlotOffer,
    moves: bool,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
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

impl PlotDeal {
    fn price(&self) -> i64 {
        let price = if self.moves {
            self.offer.move_price
        } else {
            self.offer.purchase_price
        };
        price as i64
    }

    fn settle(self, sim: &mut SimState) {
        sim.player.money -= self.price();
        let owner = sim.player.name.clone();
        let plot = self.offer.plot_id;
        let mut house = self.offer.house;
        house.owner_name = Some(owner.clone());
        let housing = &mut sim.housing;
        let moved = housing.owned_houses.iter().position(|owned| {
            self.moves && owned.house_name.as_deref() == Some(&self.offer.previous_house)
        });
        if let Some(index) = moved {
            let previous = housing.owned_houses.remove(index);
            if previous.neighborhood_guid == house.neighborhood_guid {
                housing.neighborhood.vacate_plot(previous.plot_id as i32);
            }
            house.house_name = previous.house_name;
            house.house_guid = previous.house_guid;
        }
        housing.owned_houses.push(house);
        housing.neighborhood.occupy_plot(plot, owner);
    }
}

/// INFERRED: the service refuses a player without the money. The result comes before the close.
pub(super) fn complete(state: &mut LuaState, deal: PlotDeal, accepted: bool) -> LuaResult<()> {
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
