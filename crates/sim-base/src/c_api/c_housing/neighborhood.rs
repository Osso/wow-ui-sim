//! Host-supplied cornerstone interaction and neighborhood observations.

use super::current_house::HouseInfo;
use super::plot_purchase::PlotOffer;

/// `Enum.HousingPlotOwnerType`: None and Self.
const PLOT_WITHOUT_OWNER: i32 = 0;
const PLOT_OF_PLAYER: i32 = 3;

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct NeighborhoodState {
    pub cornerstone: Option<Cornerstone>,
    pub can_return_after_visit: bool,
    pub is_owner: bool,
    pub plots: Vec<Plot>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Cornerstone {
    pub house: HouseInfo,
    pub neighborhood: NeighborhoodInfo,
    pub purchase_mode: i32,
    pub discounted_move_price: f64,
    pub move_cooldown_time: f64,
    pub previous_house_identifier: String,
    pub cant_purchase_reason: i32,
    pub plot_available: bool,
    pub plot_owned: bool,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NeighborhoodInfo {
    pub neighborhood_type: i32,
    pub neighborhood_owner_type: i32,
    pub neighborhood_name: String,
    #[serde(rename = "neighborhoodGUID")]
    pub neighborhood_guid: String,
    #[serde(rename = "ownerGUID")]
    pub owner_guid: String,
    pub suggestion_reason: Option<i32>,
    pub owner_name: Option<String>,
    pub location_name: Option<String>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Plot {
    #[serde(rename = "plotID")]
    pub plot_id: i32,
    #[serde(rename = "plotDataID")]
    pub plot_data_id: i32,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub owner_type: i32,
    pub plot_cost: Option<f64>,
    pub owner_name: Option<String>,
}

impl NeighborhoodState {
    #[cfg(modern_retail_api)]
    pub fn has_plot(&self, plot_id: i32) -> bool {
        self.plots.iter().any(|plot| plot.plot_id == plot_id)
    }

    pub fn offered_plot(&self) -> Option<PlotOffer> {
        let stone = self.cornerstone.as_ref()?;
        let mut house = stone.house.clone();
        house.neighborhood_name = Some(stone.neighborhood.neighborhood_name.clone());
        house.neighborhood_guid = Some(stone.neighborhood.neighborhood_guid.clone());
        Some(PlotOffer {
            neighborhood_guid: stone.neighborhood.neighborhood_guid.clone(),
            plot_id: house.plot_id as i32,
            purchase_price: house.plot_cost.unwrap_or_default(),
            move_price: stone.discounted_move_price,
            previous_house: stone.previous_house_identifier.clone(),
            house,
        })
    }

    pub(super) fn occupy_plot(&mut self, plot_id: i32, owner: String) {
        self.set_plot_owner(plot_id, PLOT_OF_PLAYER, Some(owner));
        if let Some(stone) = self.cornerstone.as_mut()
            && stone.house.plot_id as i32 == plot_id
        {
            stone.plot_available = false;
            stone.plot_owned = true;
        }
    }

    pub fn vacate_plot(&mut self, plot_id: i32) {
        self.set_plot_owner(plot_id, PLOT_WITHOUT_OWNER, None);
    }

    fn set_plot_owner(&mut self, plot_id: i32, owner_type: i32, owner_name: Option<String>) {
        if let Some(plot) = self.plots.iter_mut().find(|plot| plot.plot_id == plot_id) {
            plot.owner_type = owner_type;
            plot.owner_name = owner_name;
        }
    }

    pub fn cornerstone_is_open(&self, plot_id: i32) -> bool {
        self.cornerstone
            .as_ref()
            .is_some_and(|stone| stone.house.plot_id as i32 == plot_id)
    }

    pub fn close_cornerstone(&mut self) {
        self.cornerstone = None;
    }

    pub fn set_owner(&mut self, is_owner: bool) {
        self.is_owner = is_owner;
    }
}
