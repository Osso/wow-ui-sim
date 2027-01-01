//! Map art: the client's own tables where they are pinned, else the shared catalog.

pub use sim_data::map_art::MapArtInfo;
#[cfg(client_map_tables)]
pub use sim_data::map_art::MapArtLayer;

#[cfg(client_map_tables)]
mod client_art {
    use super::{MapArtInfo, MapArtLayer};
    use crate::client_map_tables as tables;
    use std::collections::{BTreeMap, HashMap};
    use std::sync::LazyLock;

    /// Art of each UI map. Every `UiMapXMapArt` row of the pinned exports has phase 0.
    pub(super) static BY_MAP: LazyLock<HashMap<u32, MapArtInfo>> = LazyLock::new(|| {
        let layers = layers_by_style();
        let tiles = tiles_by_art();
        let styles: HashMap<u32, u32> = tables::rows(tables::UI_MAP_ART)
            .map(|row| (tables::number(&row, 0), tables::number(&row, 3)))
            .collect();
        tables::rows(tables::UI_MAP_X_MAP_ART)
            .map(|row| {
                let art_id: u32 = tables::number(&row, 2);
                let info = MapArtInfo {
                    art_id,
                    layers: layers[&styles[&art_id]],
                    tiles: tiles[&art_id],
                };
                (tables::number(&row, 3), info)
            })
            .collect()
    });

    fn layers_by_style() -> HashMap<u32, &'static [MapArtLayer]> {
        let mut styles: HashMap<u32, BTreeMap<u32, MapArtLayer>> = HashMap::new();
        for row in tables::rows(tables::UI_MAP_ART_STYLE_LAYER) {
            let layer = MapArtLayer {
                layer_width: tables::number(&row, 2),
                layer_height: tables::number(&row, 3),
                tile_width: tables::number(&row, 4),
                tile_height: tables::number(&row, 5),
                min_scale: tables::number(&row, 6),
                max_scale: tables::number(&row, 7),
                additional_zoom_steps: tables::number(&row, 8),
            };
            styles
                .entry(tables::number(&row, 9))
                .or_default()
                .insert(tables::number(&row, 1), layer);
        }
        styles
            .into_iter()
            .map(|(style, layers)| (style, leak(layers.into_values())))
            .collect()
    }

    /// Tile files per art and layer, in row-major order.
    fn tiles_by_art() -> HashMap<u32, &'static [&'static [u32]]> {
        type Tiles = BTreeMap<(u32, u32), u32>;
        let mut arts: HashMap<u32, BTreeMap<u32, Tiles>> = HashMap::new();
        for row in tables::rows(tables::UI_MAP_ART_TILE) {
            arts.entry(tables::number(&row, 5))
                .or_default()
                .entry(tables::number(&row, 3))
                .or_default()
                .insert(
                    (tables::number(&row, 1), tables::number(&row, 2)),
                    tables::number(&row, 4),
                );
        }
        arts.into_iter()
            .map(|(art, layers)| {
                let layers = layers.into_values().map(|tiles| leak(tiles.into_values()));
                (art, leak(layers))
            })
            .collect()
    }

    /// The catalog lives as long as the process, like the generated one.
    fn leak<T>(items: impl Iterator<Item = T>) -> &'static [T] {
        items.collect::<Vec<_>>().leak()
    }
}

#[cfg(all(client_map_tables, not(feature = "client-wowforever")))]
pub fn get_map_art(id: u32) -> Option<&'static MapArtInfo> {
    client_art::BY_MAP.get(&id)
}

#[cfg(feature = "client-wowforever")]
pub fn get_map_art(id: u32) -> Option<&'static MapArtInfo> {
    client_art::BY_MAP
        .get(&id)
        .or_else(|| sim_data::map_art::get_map_art(id))
}

#[cfg(not(client_map_tables))]
pub fn get_map_art(id: u32) -> Option<&'static MapArtInfo> {
    sim_data::map_art::get_map_art(id)
}
