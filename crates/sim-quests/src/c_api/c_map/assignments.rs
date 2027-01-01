pub(super) use sim_base::c_api::c_map::assignments::Assignment;
#[cfg(feature = "client-wowforever")]
pub(super) use sim_base::c_api::c_map::assignments::Point;
pub(super) use sim_base::c_api::c_map::assignments::rows_of;
pub(super) use sim_base::c_api::c_map::assignments::table;
#[cfg(not(feature = "client-wrath"))]
use std::sync::OnceLock;

pub(super) fn assignments() -> &'static [Assignment] {
    &table().rows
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
