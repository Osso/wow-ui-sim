use super::*;

#[cfg(client_ui_map_table)]
#[path = "maps_client.rs"]
mod client;

/// Maps in `SimState.maps` of the clients that use the shared Retail `UiMap` table.
/// Only these maps take map groups, levels and unit positions.
#[cfg(not(client_ui_map_table))]
const LISTED_MAPS: &[u32] = &[
    1, 13, 23, 27, 42, 50, 70, 75, 84, 91, 93, 108, 109, 112, 114, 117, 118, 120, 121, 122, 123,
    128, 169, 198, 207, 249, 379, 390, 504, 534, 543, 646, 680, 862, 863, 885, 895, 946, 947, 1409,
    1462, 1527, 1530, 1533, 1543, 1550, 1670, 1970, 2200, 2214, 2248, 2255, 2346, 2371, 2395, 2424,
];

pub(in crate::lua_api::state) fn default_maps() -> HashMap<i32, MapData> {
    #[cfg(client_ui_map_table)]
    let mut maps = client::maps();
    #[cfg(not(client_ui_map_table))]
    let mut maps = listed_maps();
    link_children(&mut maps);
    maps
}

fn link_children(maps: &mut HashMap<i32, MapData>) {
    let mut links: Vec<(i32, i32)> = maps
        .values()
        .map(|map| (map.parent_map_id, map.ui_map_id))
        .collect();
    links.sort_unstable();
    for (parent, child) in links {
        if let Some(parent) = maps.get_mut(&parent) {
            parent.child_map_ids.push(child);
        }
    }
}

#[cfg(not(client_ui_map_table))]
fn listed_maps() -> HashMap<i32, MapData> {
    LISTED_MAPS
        .iter()
        .map(|&id| {
            let info = crate::ui_maps::get_ui_map(id).expect("listed map must be in UiMap");
            (id as i32, listed_map(id as i32, info))
        })
        .collect()
}

#[cfg(not(client_ui_map_table))]
fn listed_map(ui_map_id: i32, info: &crate::ui_maps::UiMapInfo) -> MapData {
    MapData {
        ui_map_id,
        name: info.name.into(),
        map_type: info.map_type as i32,
        parent_map_id: info.parent_map_id as i32,
        flags: if cfg!(feature = "retail-12-1-5") {
            info.flags as i32
        } else {
            0
        },
        child_map_ids: Vec::new(),
        child_rects: Vec::new(),
        rect_on_parent: None,
        map_group_id: None,
        map_group_relative_height_index: 0,
        levels: None,
    }
}
