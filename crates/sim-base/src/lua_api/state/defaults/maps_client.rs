//! Map list of a client that has its own `UiMap` export.

use super::*;
use crate::client_map_tables as tables;

pub(super) fn maps() -> HashMap<i32, MapData> {
    tables::rows(tables::UI_MAP)
        .map(|row| map_entry(&row))
        .map(|map| (map.ui_map_id, map))
        .collect()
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
        rect_on_parent: None,
        map_group_id: None,
        map_group_relative_height_index: 0,
        levels: levels(row),
    }
}

/// The table has no pet levels: 0.
#[cfg(classic_client_api)]
fn levels(row: &[&str]) -> Option<[u32; 4]> {
    let (min, max) = (tables::number(row, 11), tables::number(row, 12));
    (max > 0).then_some([min, max, 0, 0])
}

/// The Forever table refers to `ContentTuning`, which is not here.
#[cfg(not(classic_client_api))]
fn levels(_row: &[&str]) -> Option<[u32; 4]> {
    None
}
