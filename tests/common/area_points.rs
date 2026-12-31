//! Map points for tests of clients that have none at the start.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::AreaPoiInfo;

/// Supply point 7000 on map 84, without an end, and point 7001 on map 13, which ends in one hour.
pub fn supply_area_points(env: &WowLuaEnv) {
    let portals = AreaPoiInfo {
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
    };
    let invasion = AreaPoiInfo {
        area_poi_id: 7001,
        name: "Legion Invasion".into(),
        ui_map_id: Some(13),
        position: (0.41, 0.62),
        atlas_name: Some("DemonInvasion3".into()),
        description: Some("A demonic incursion.".into()),
        is_current_event: true,
        should_glow: true,
        seconds_left: Some(3600),
        ..portals.clone()
    };
    let points = [portals, invasion].map(|point| (point.area_poi_id, point));
    env.state().borrow_mut().area_pois.extend(points);
}
