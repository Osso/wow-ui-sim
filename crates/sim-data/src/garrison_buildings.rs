//! Garrison buildings, plots, specializations and site levels (Retail and PTR).
//!
//! `tools/gen_garrison_buildings.py` writes the rows and lists their columns.

use crate::garrison_rows::{Columns, Row, garrison_rows, insert_row, read_rows};
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub static CATALOGUE: LazyLock<Catalogue> =
    LazyLock::new(|| Catalogue::parse(include_str!("../data/blizzard/garrison_buildings.tsv")));

#[derive(Default)]
pub struct Catalogue {
    pub buildings: BTreeMap<u32, Building>,
    pub plots: BTreeMap<u32, Plot>,
    pub plot_buildings: Vec<PlotBuilding>,
    pub plot_instances: BTreeMap<u32, PlotInstance>,
    pub specializations: BTreeMap<u32, Specialization>,
    pub site_levels: BTreeMap<u32, SiteLevel>,
    pub site_plots: BTreeMap<u32, SitePlot>,
    pub building_pictures: Vec<BuildingPicture>,
    pub garrison_types: BTreeMap<u32, GarrisonType>,
    pub garrison_maps: BTreeMap<u32, GarrisonMap>,
}

garrison_rows! {
    pub struct Building {
        pub horde_name: String,
        pub alliance_name: String,
        pub description: String,
        pub tooltip: String,
        pub garrison_type: u32,
        pub building_type: u32,
        pub level: u32,
        pub build_seconds: u32,
        pub currency_id: u32,
        pub currency_cost: u32,
        pub gold_cost: u32,
        pub horde_texture_kit: String,
        pub alliance_texture_kit: String,
        pub icon: u32,
        pub max_followers: u32,
        pub order_capacity: u32,
        pub ability_id: u32,
        pub flags: u32,
    }

    pub struct Plot {
        pub name: String,
        pub plot_type: u32,
        pub first_upgrade_requirement: u32,
        pub second_upgrade_requirement: u32,
    }

    /// A building that fits on a plot.
    pub struct PlotBuilding {
        pub plot_id: u32,
        pub building_id: u32,
    }

    pub struct PlotInstance {
        pub name: String,
        pub plot_id: u32,
    }

    pub struct Specialization {
        pub name: String,
        pub tooltip: String,
        pub building_type: u32,
        pub kind: u32,
        pub building_level: u32,
        pub icon: u32,
        pub parameter: f64,
    }

    pub struct SiteLevel {
        pub site_id: u32,
        pub garrison_level: u32,
        pub map_id: u32,
        pub town_hall_x: f64,
        pub town_hall_y: f64,
        pub upgrade_movie_id: u32,
        pub texture_kit: String,
        pub max_building_level: u32,
        pub upgrade_cost: u32,
        pub upgrade_gold_cost: u32,
    }

    /// A plot of a site level.
    pub struct SitePlot {
        pub site_level_id: u32,
        pub plot_instance_id: u32,
        pub marker_x: f64,
        pub marker_y: f64,
        pub marker_size: u32,
    }

    /// The picture of a building on a plot of a site level.
    pub struct BuildingPicture {
        pub building_id: u32,
        pub site_plot_id: u32,
        pub offset_x: f64,
        pub offset_y: f64,
        pub atlas: String,
    }

    /// A map with the flag "garrison".
    pub struct GarrisonMap {
        pub name: String,
    }

    pub struct GarrisonType {
        pub expansion: u32,
        pub flags: u32,
        pub first_map_id: u32,
        pub second_map_id: u32,
    }
}

impl Building {
    pub fn name(&self, horde: bool) -> &str {
        if horde {
            &self.horde_name
        } else {
            &self.alliance_name
        }
    }
}

impl Catalogue {
    fn parse(rows: &str) -> Self {
        let mut catalogue = Self::default();
        read_rows(rows, |tag, row| catalogue.add(tag, row));
        catalogue
    }

    fn add(&mut self, tag: &str, row: Columns) {
        match tag {
            "B" => insert_row(&mut self.buildings, row),
            "P" => insert_row(&mut self.plots, row),
            "O" => self.plot_buildings.push(PlotBuilding::read(row)),
            "N" => insert_row(&mut self.plot_instances, row),
            "Z" => insert_row(&mut self.specializations, row),
            "L" => insert_row(&mut self.site_levels, row),
            "I" => insert_row(&mut self.site_plots, row),
            "A" => self.building_pictures.push(BuildingPicture::read(row)),
            "T" => insert_row(&mut self.garrison_types, row),
            "M" => insert_row(&mut self.garrison_maps, row),
            _ => panic!("unknown garrison row {tag:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_building_has_a_name_for_each_faction() {
        let building = &CATALOGUE.buildings[&8];
        assert_eq!(building.horde_name, "War Mill");
        assert_eq!(building.alliance_name, "Dwarven Bunker");
    }

    #[test]
    fn every_plot_link_has_its_rows() {
        for link in &CATALOGUE.plot_buildings {
            assert!(CATALOGUE.plots.contains_key(&link.plot_id));
            assert!(CATALOGUE.buildings.contains_key(&link.building_id));
        }
        for plot in CATALOGUE.site_plots.values() {
            assert!(CATALOGUE.site_levels.contains_key(&plot.site_level_id));
            assert!(
                CATALOGUE
                    .plot_instances
                    .contains_key(&plot.plot_instance_id)
            );
        }
    }
}
