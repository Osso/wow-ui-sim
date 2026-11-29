//! Forever 70707 art catalog for the default map and its parents.

pub use sim_data::map_art::{MAP_ART_DB, MapArtInfo, MapArtLayer};

#[cfg(feature = "client-wowforever")]
static CAMELOT_DEFAULT_ART: phf::Map<u32, MapArtInfo> = phf::phf_map! {
    947u32 => MapArtInfo { art_id: 2141, layers: &[MapArtLayer { layer_width: 1002, layer_height: 668, tile_width: 256, tile_height: 256, additional_zoom_steps: 2, min_scale: 1f32, max_scale: 2.1400001049f32 }], tiles: &[&[8025428, 8025432, 8025433, 8025434, 8025435, 8025436, 8025437, 8025438, 8025439, 8025429, 8025430, 8025431]] },
    1415u32 => MapArtInfo { art_id: 2140, layers: &[MapArtLayer { layer_width: 1002, layer_height: 668, tile_width: 256, tile_height: 256, additional_zoom_steps: 2, min_scale: 1f32, max_scale: 2.1400001049f32 }], tiles: &[&[8023297, 8023301, 8023302, 8023303, 8023304, 8023305, 8023306, 8023307, 8023308, 8023298, 8023299, 8023300]] },
    1436u32 => MapArtInfo { art_id: 2165, layers: &[MapArtLayer { layer_width: 1002, layer_height: 668, tile_width: 256, tile_height: 256, additional_zoom_steps: 2, min_scale: 1f32, max_scale: 2.1400001049f32 }], tiles: &[&[8067822, 8067826, 8067827, 8067828, 8067829, 8067830, 8067831, 8067832, 8067833, 8067823, 8067824, 8067825]] },
};

pub fn get_map_art(id: u32) -> Option<&'static MapArtInfo> {
    #[cfg(feature = "client-wowforever")]
    if let Some(art) = CAMELOT_DEFAULT_ART.get(&id) {
        return Some(art);
    }
    sim_data::map_art::get_map_art(id)
}
