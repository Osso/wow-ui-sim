//! World map tables of the clients that read them from their own exports.
//!
//! Provenance: `data/db2/<build>/*provenance.json`.

#[cfg(feature = "client-wowforever")]
macro_rules! map_table {
    ($file:literal) => {
        include_str!(concat!("../data/db2/wowforever-1.60.1.70707/", $file))
    };
}
#[cfg(feature = "client-mists")]
macro_rules! map_table {
    ($file:literal) => {
        include_str!(concat!("../data/db2/mists-5.5.4.70268/", $file))
    };
}
#[cfg(not(any(feature = "client-wowforever", feature = "client-mists")))]
macro_rules! map_table {
    ($file:literal) => {
        include_str!(concat!("../data/db2/era-1.15.9.70576/", $file))
    };
}

pub(crate) const UI_MAP: &str = map_table!("UiMap.csv");

/// The tables that Mists does not have here.
#[cfg(client_map_tables)]
mod map_content {
    pub(crate) const UI_MAP_ASSIGNMENT: &str = map_table!("UiMapAssignment.csv");
    pub(crate) const UI_MAP_X_MAP_ART: &str = map_table!("UiMapXMapArt.csv");
    pub(crate) const UI_MAP_ART: &str = map_table!("UiMapArt.csv");
    pub(crate) const UI_MAP_ART_TILE: &str = map_table!("UiMapArtTile.csv");
    pub(crate) const UI_MAP_ART_STYLE_LAYER: &str = map_table!("UiMapArtStyleLayer.csv");
    pub(crate) const ZONE_POSITION_RUNS: &str = map_table!("ZonePositionRuns.csv");
    pub(crate) const ZONE_POSITION_AREAS: &str = map_table!("ZonePositionAreas.csv");
    pub(crate) const WORLD_MAP_OVERLAY: &str = map_table!("WorldMapOverlay.csv");
    pub(crate) const WORLD_MAP_OVERLAY_TILE: &str = map_table!("WorldMapOverlayTile.csv");
}
#[cfg(client_map_tables)]
pub(crate) use map_content::*;

/// The columns of each data row. No text column of these exports contains a comma.
pub(crate) fn rows(table: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    table.lines().skip(1).map(|line| line.split(',').collect())
}

pub(crate) fn number<T: std::str::FromStr>(row: &[&str], column: usize) -> T {
    row[column]
        .parse()
        .unwrap_or_else(|_| panic!("map table column {column} is not a number: {row:?}"))
}
