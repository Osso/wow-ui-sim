//! Map list of a client that has its own `UiMap` and `UiMapAssignment` exports.

use super::*;
use crate::c_api::c_map::rect_on_map;
use crate::client_map_tables as tables;

pub(super) fn maps() -> HashMap<i32, MapData> {
    let mut maps: HashMap<i32, MapData> = tables::rows(tables::UI_MAP)
        .map(|row| map_entry(&row))
        .map(|map| (map.ui_map_id, map))
        .collect();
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
    for map in maps.values_mut() {
        map.child_rects = child_rects(map);
    }
    maps
}

fn map_entry(row: &[&str]) -> MapData {
    let id = tables::number(row, 1);
    let parent = tables::number(row, 2);
    MapData {
        ui_map_id: id,
        name: row[0].trim_matches('"').into(),
        map_type: tables::number(row, 5),
        parent_map_id: parent,
        flags: tables::number(row, 3),
        child_map_ids: Vec::new(),
        child_rects: Vec::new(),
        rect_on_parent: rect_on_map(id, parent),
        map_group_id: None,
        map_group_relative_height_index: 0,
        levels: None,
    }
}

/// INFERRED: where regions overlap, the smaller map is found first, so a city wins
/// over the zone around it.
fn child_rects(map: &MapData) -> Vec<MapChildRect> {
    let area = |rect: &MapChildRect| (rect.right - rect.left) * (rect.bottom - rect.top);
    let mut rects: Vec<MapChildRect> = map
        .child_map_ids
        .iter()
        .filter_map(|&child| {
            let rect = rect_on_map(child, map.ui_map_id)?;
            Some(MapChildRect {
                map_id: child,
                left: rect.left,
                right: rect.right,
                top: rect.top,
                bottom: rect.bottom,
            })
        })
        .collect();
    rects.sort_by(|a, b| area(a).total_cmp(&area(b)));
    rects
}
