//! World regions of the maps, from the `UiMapAssignment` rows of the client. Region axes
//! follow the existing Retail world-position projection: world X decreases with map Y,
//! Y with map X (INFERRED, R88h110).
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub(super) type Point = (f64, f64);

pub(super) struct Assignment {
    pub(super) ui_map: i32,
    /// `OrderIndex`; 0 on Retail, PTR and Wrath, where the generated rows do not have it.
    pub(super) order_index: i32,
    pub(super) continent: i32,
    /// `AreaTable` ID; 0 for a map of the whole world map.
    pub(super) area: i32,
    /// `WMOGroupID` and `WMODoodadPlacementID`. INFERRED as native selectors 9 and 8 from
    /// the column order of WoWDBDefs `UiMapAssignment.dbd`, which names the export columns.
    pub(super) wmo_group: i32,
    pub(super) wmo_doodad: i32,
    pub(super) ui_min: Point,
    pub(super) ui_max: Point,
    pub(super) region_min: Point,
    pub(super) region_max: Point,
}

#[cfg(client_ui_map_table)]
fn client_rows() -> impl Iterator<Item = Assignment> {
    use crate::client_map_tables as tables;
    tables::rows(tables::UI_MAP_ASSIGNMENT).map(|row| {
        let coordinate = |column| tables::number::<f64>(&row, column);
        Assignment {
            ui_map: tables::number(&row, 11),
            order_index: tables::number(&row, 12),
            continent: tables::number(&row, 13),
            area: tables::number(&row, 14),
            wmo_group: tables::number(&row, 16),
            wmo_doodad: tables::number(&row, 15),
            ui_min: (coordinate(0), coordinate(1)),
            ui_max: (coordinate(2), coordinate(3)),
            region_min: (coordinate(4), coordinate(5)),
            region_max: (coordinate(7), coordinate(8)),
        }
    })
}

/// Retail and PTR have their rows as generated source. Wrath reads the Retail rows; the
/// zone regions are INFERRED equal.
#[cfg(not(client_ui_map_table))]
fn client_rows() -> impl Iterator<Item = Assignment> {
    let point = |[x, y]: [f32; 2]| (f64::from(x), f64::from(y));
    sim_data_profile::ui_map_assignments::UI_MAP_ASSIGNMENTS
        .iter()
        .flat_map(|(ui_map, rows)| rows.iter().map(move |row| (*ui_map as i32, row)))
        .map(move |(ui_map, row)| Assignment {
            ui_map,
            order_index: 0,
            continent: row.map_id,
            area: row.area_id as i32,
            wmo_group: row.wmo_group_id as i32,
            wmo_doodad: row.wmo_doodad_placement_id as i32,
            ui_min: point(row.ui_min),
            ui_max: point(row.ui_max),
            region_min: point(row.region_min),
            region_max: point(row.region_max),
        })
}

pub(super) struct AssignmentTable {
    /// In file order; on Retail, PTR and Wrath by UI map, then in file order.
    rows: Vec<Assignment>,
    /// Row indexes of each UI map, in file order.
    pub(super) by_map: BTreeMap<i32, Vec<usize>>,
}

pub(super) fn table() -> &'static AssignmentTable {
    static TABLE: OnceLock<AssignmentTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let rows: Vec<Assignment> = client_rows().collect();
        let mut by_map: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
        for (index, row) in rows.iter().enumerate() {
            by_map.entry(row.ui_map).or_default().push(index);
        }
        AssignmentTable { rows, by_map }
    })
}

pub(super) fn assignments() -> &'static [Assignment] {
    &table().rows
}

/// The rows of one UI map, in file order.
pub(super) fn rows_of(ui_map: i32) -> impl Iterator<Item = &'static Assignment> {
    let table = table();
    let indexes = table.by_map.get(&ui_map).into_iter().flatten();
    indexes.map(move |&index| &table.rows[index])
}

/// `UiMap.System`; 0 for a map without a row.
#[cfg(not(feature = "client-wrath"))]
pub(super) fn map_system(ui_map: i32) -> i32 {
    static SYSTEMS: OnceLock<std::collections::HashMap<i32, i32>> = OnceLock::new();
    let systems = SYSTEMS.get_or_init(|| crate::client_map_tables::map_systems().collect());
    systems.get(&ui_map).copied().unwrap_or(0)
}

/// Wrath has no `UiMap` export here; its listed maps are INFERRED to have system 0.
#[cfg(feature = "client-wrath")]
pub(super) fn map_system(_ui_map: i32) -> i32 {
    0
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn first_assigned_world_map_id(ui_map_id: i32) -> Option<i32> {
    rows_of(ui_map_id).next().map(|row| row.continent)
}

#[cfg(feature = "client-wowforever")]
pub(super) fn assignment_sizes(ui_map: i32) -> impl Iterator<Item = Point> {
    rows_of(ui_map).map(|row| {
        let ui_span = (row.ui_max.0 - row.ui_min.0, row.ui_max.1 - row.ui_min.1);
        let world_span = (
            row.region_max.0 - row.region_min.0,
            row.region_max.1 - row.region_min.1,
        );
        super::world_size::calculate_size(ui_span, world_span)
    })
}
