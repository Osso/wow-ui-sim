//! World map tables of the clients that read them from their own exports.
//!
//! PTR reads the Retail tables: its export gives the same rows (12.1.7.70493).
//!
//! Provenance: `data/blizzard/db2/<build>/*provenance.json`.

#[cfg(feature = "client-wowforever")]
macro_rules! map_table {
    ($file:literal) => {
        include_str!(concat!(
            "../../../data/blizzard/db2/wowforever-1.60.1.70707/",
            $file
        ))
    };
}
#[cfg(feature = "client-mists")]
macro_rules! map_table {
    ($file:literal) => {
        include_str!(concat!(
            "../../../data/blizzard/db2/mists-5.5.4.70268/",
            $file
        ))
    };
}
#[cfg(feature = "retail-12-1-5")]
macro_rules! map_table {
    ($file:literal) => {
        include_str!(concat!(
            "../../../data/blizzard/db2/retail-12.1.5.70783/",
            $file
        ))
    };
}
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
macro_rules! map_table {
    ($file:literal) => {
        include_str!(concat!(
            "../../../data/blizzard/db2/era-1.15.9.70003/",
            $file
        ))
    };
}

pub const ZONE_POSITION_RUNS: &str = map_table!("ZonePositionRuns.csv");
pub const ZONE_POSITION_AREAS: &str = map_table!("ZonePositionAreas.csv");
#[cfg(client_ui_map_table)]
pub const UI_MAP: &str = map_table!("UiMap.csv");
#[cfg(client_ui_map_table)]
pub(crate) const UI_MAP_ASSIGNMENT: &str = map_table!("UiMapAssignment.csv");
/// Only the maps with a system other than 0.
#[cfg(not(client_ui_map_table))]
const UI_MAP_SYSTEM: &str = map_table!("UiMapSystem.csv");

/// The tables that Mists, Retail and PTR do not have here.
#[cfg(client_map_tables)]
mod map_content {
    pub(crate) const UI_MAP_X_MAP_ART: &str = map_table!("UiMapXMapArt.csv");
    pub(crate) const UI_MAP_ART: &str = map_table!("UiMapArt.csv");
    pub(crate) const UI_MAP_ART_TILE: &str = map_table!("UiMapArtTile.csv");
    pub(crate) const UI_MAP_ART_STYLE_LAYER: &str = map_table!("UiMapArtStyleLayer.csv");
    pub(crate) const WORLD_MAP_OVERLAY: &str = map_table!("WorldMapOverlay.csv");
    pub(crate) const WORLD_MAP_OVERLAY_TILE: &str = map_table!("WorldMapOverlayTile.csv");
}
#[cfg(client_map_tables)]
pub(crate) use map_content::*;

/// `UiMap.System` by map ID.
#[cfg(client_ui_map_table)]
pub fn map_systems() -> impl Iterator<Item = (i32, i32)> {
    rows(UI_MAP).map(|row| (number(&row, 1), number(&row, 4)))
}

/// `UiMap.System` by map ID; a map that is not here has system 0.
#[cfg(not(client_ui_map_table))]
pub fn map_systems() -> impl Iterator<Item = (i32, i32)> {
    rows(UI_MAP_SYSTEM).map(|row| (number(&row, 0), number(&row, 1)))
}

/// The columns of each data row. No text column of these exports contains a comma.
pub fn rows(table: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    table.lines().skip(1).map(|line| line.split(',').collect())
}

pub fn number<T: std::str::FromStr>(row: &[&str], column: usize) -> T {
    row[column]
        .parse()
        .unwrap_or_else(|_| panic!("map table column {column} is not a number: {row:?}"))
}
