//! The buildings of the garrison: details, construction and the requests of the architect.
//!
//! Contract: `docs/specs/garrison-state.md` (answer 523-C). The simulated server answers a
//! request at once and sends the events that the original architect listens to.

use super::architect::ArchitectSnapshot;
use super::architect::OwnedBuilding;
use super::architect::Plot;
use crate::c_api::garrison_catalogue;
use crate::server_time::server_time_seconds;
use sim_data::garrison_buildings::Building as BuildingRow;
const WOD_GARRISON: u8 = 2;

pub fn now() -> i64 {
    server_time_seconds() as i64
}

impl OwnedBuilding {
    pub fn row(&self) -> Option<&'static BuildingRow> {
        garrison_catalogue::building(self.building_id)
    }

    pub fn build_seconds(&self) -> u32 {
        self.row().map_or(0, |row| row.build_seconds)
    }

    pub fn seconds_left(&self) -> i64 {
        if self.active {
            return 0;
        }
        (self.start_time + i64::from(self.build_seconds()) - now()).max(0)
    }

    pub fn is_under_construction(&self) -> bool {
        self.seconds_left() > 0
    }

    pub fn can_activate(&self) -> bool {
        !self.active && !self.is_under_construction()
    }
}

pub fn category_of_plot(plot_id: u32) -> Option<u32> {
    let plot = garrison_catalogue::buildings()?
        .plot_instances
        .get(&plot_id)?;
    Some(plot.plot_id)
}

impl super::GarrisonLandingPage {
    /// INFERRED: the player owns the garrisons of the host inputs. Type 0 is none.
    pub fn owns(&self, kind: u8) -> bool {
        let is_shown = self.garrison_type == Some(u32::from(kind))
            || self.minimap_button_records.contains_key(&kind);
        kind != 0 && (is_shown || (kind == WOD_GARRISON && self.architect.is_some()))
    }
}

impl ArchitectSnapshot {
    /// The map, plots and costs of the next level of the same site. Without a known site only the
    /// level changes.
    pub fn reach_next_level(&mut self) -> Option<()> {
        self.level += 1;
        self.can_upgrade = false;
        let rows = garrison_catalogue::buildings()?;
        let mut levels = rows.site_levels.values();
        let site = levels
            .find(|row| row.texture_kit == self.map_texture_kit)?
            .site_id;
        let at_level = |level| {
            let mut levels = rows.site_levels.iter();
            levels.find(|(_, row)| (row.site_id, row.garrison_level) == (site, level))
        };
        let (site_level_id, next) = at_level(self.level)?;
        self.map_texture_kit = next.texture_kit.clone();
        (self.town_hall_x, self.town_hall_y) = (next.town_hall_x, next.town_hall_y);
        // A row holds the price of the step from its level to the next one.
        self.material_upgrade_cost = next.upgrade_cost;
        self.gold_upgrade_cost = next.upgrade_gold_cost;
        let plots = rows.site_plots.values();
        self.plots = plots
            .filter(|plot| plot.site_level_id == *site_level_id)
            .filter_map(|plot| {
                Some(Plot {
                    id: plot.plot_instance_id,
                    size: plot.marker_size,
                    category_id: category_of_plot(plot.plot_instance_id)?,
                    x: plot.marker_x,
                    y: plot.marker_y,
                })
            })
            .collect();
        Some(())
    }
}
