//! Purchase of the plot of the open cornerstone, and move of the house to it.
//!
//! Evidence: clean-room answer 576. The calls send a request and change nothing; the reply
//! changes the owned houses, the plots and the money.

use super::current_house::HouseInfo;
use crate::lua_api::SimState;

/// The plot of a cornerstone as its window offers it.
#[derive(Clone, Debug)]
pub struct PlotOffer {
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
pub struct PlotDeal {
    pub offer: PlotOffer,
    pub moves: bool,
}

impl PlotDeal {
    pub fn price(&self) -> i64 {
        let price = if self.moves {
            self.offer.move_price
        } else {
            self.offer.purchase_price
        };
        price as i64
    }

    pub fn settle(self, sim: &mut SimState) {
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
