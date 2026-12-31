use super::*;

/// Example points of the simulator, each only on a client whose map table has its map.
pub(in crate::lua_api::state) fn default_area_pois() -> HashMap<i32, AreaPoiInfo> {
    [
        stormwind_portal_room_poi(),
        legion_invasion_poi(),
        warsong_gulch_poi(),
        cinderbrew_meadery_poi(),
        darkmoon_island_poi(),
    ]
    .into_iter()
    .filter(|point| point.ui_map_id.is_some_and(client_has_map))
    .map(|p| (p.area_poi_id, p))
    .collect()
}

#[cfg(client_ui_map_table)]
fn client_has_map(id: i32) -> bool {
    use crate::client_map_tables::{UI_MAP, number, rows};
    rows(UI_MAP).any(|row| number::<i32>(&row, 1) == id)
}

/// The map list of Wrath here is the one of Retail. The `UiMap` table of Wrath has no map of these points.
#[cfg(not(client_ui_map_table))]
fn client_has_map(id: i32) -> bool {
    !cfg!(feature = "client-wrath") && crate::ui_maps::get_ui_map(id as u32).is_some()
}

fn stormwind_portal_room_poi() -> AreaPoiInfo {
    AreaPoiInfo {
        area_poi_id: 7000,
        name: "Stormwind Portal Room".into(),
        ui_map_id: Some(84),
        position: (0.52, 0.38),
        atlas_name: Some("Mage-Portal".into()),
        description: Some("Portals to every capital city.".into()),
        faction_id: None,
        icon_widget_set: None,
        linked_ui_map_id: None,
        is_current_event: false,
        should_glow: false,
        is_suppressible: false,
        is_locked: false,
        seconds_left: None,
    }
}

fn legion_invasion_poi() -> AreaPoiInfo {
    AreaPoiInfo {
        area_poi_id: 7001,
        name: "Legion Invasion".into(),
        ui_map_id: Some(13),
        position: (0.41, 0.62),
        atlas_name: Some("DemonInvasion3".into()),
        description: Some("A demonic incursion.".into()),
        faction_id: None,
        icon_widget_set: None,
        linked_ui_map_id: None,
        is_current_event: true,
        should_glow: true,
        is_suppressible: false,
        is_locked: false,
        seconds_left: Some(3600),
    }
}

fn warsong_gulch_poi() -> AreaPoiInfo {
    AreaPoiInfo {
        area_poi_id: 1001,
        is_suppressible: false,
        is_locked: false,
        name: "Warsong Gulch".into(),
        ui_map_id: Some(1339),
        position: (0.452, 0.641),
        atlas_name: Some("worldquest-icon-pvpbattle".into()),
        description: Some("Compete in the current PvP brawl.".into()),
        faction_id: None,
        icon_widget_set: None,
        linked_ui_map_id: None,
        is_current_event: true,
        should_glow: true,
        seconds_left: None,
    }
}

fn cinderbrew_meadery_poi() -> AreaPoiInfo {
    AreaPoiInfo {
        area_poi_id: 1002,
        is_suppressible: false,
        is_locked: false,
        name: "The Cinderbrew Meadery".into(),
        ui_map_id: Some(2335),
        position: (0.518, 0.274),
        atlas_name: Some("worldquest-icon-worldevent".into()),
        description: Some("A seasonal brewing challenge.".into()),
        faction_id: None,
        icon_widget_set: None,
        linked_ui_map_id: None,
        is_current_event: true,
        should_glow: true,
        seconds_left: None,
    }
}

fn darkmoon_island_poi() -> AreaPoiInfo {
    AreaPoiInfo {
        area_poi_id: 1004,
        is_suppressible: false,
        is_locked: false,
        name: "Darkmoon Island".into(),
        ui_map_id: Some(407),
        position: (0.281, 0.734),
        atlas_name: Some("worldquest-icon-tournament".into()),
        description: Some("Take part in the traveling carnival.".into()),
        faction_id: None,
        icon_widget_set: None,
        linked_ui_map_id: None,
        is_current_event: true,
        should_glow: true,
        seconds_left: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_client_has_only_the_points_of_its_own_maps() {
        let mut points: Vec<i32> = default_area_pois().into_keys().collect();
        points.sort_unstable();
        let expected: &[i32] = if cfg!(any(client_map_tables, feature = "client-wrath")) {
            &[]
        } else if cfg!(feature = "client-mists") {
            &[1004, 7000, 7001]
        } else {
            &[1001, 1002, 1004, 7000, 7001]
        };
        assert_eq!(points, expected);
    }
}
