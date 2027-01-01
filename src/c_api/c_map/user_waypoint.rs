#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn waypoint_hyperlinks_round_trip_distinct_points() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    let ui = crate::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(env!(
        "WOW_UI_SIM_SOURCE_ROOT"
    )));
    for path in [
        "Blizzard_SharedXML/Vector2D.lua",
        "Blizzard_ObjectAPI/Mainline/UiMapPoint.lua",
    ] {
        env.exec(&std::fs::read_to_string(ui.join(path)).unwrap())
            .unwrap();
    }
    env.exec(WAYPOINT_LINK_PROBE).unwrap();
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
const WAYPOINT_LINK_PROBE: &str = r#"
        C_Map.ClearUserWaypoint()
        assert(C_Map.GetUserWaypointHyperlink() == nil)
        local function check(id, x, y, payload)
            C_Map.SetUserWaypoint(UiMapPoint.CreateFromCoordinates(id, x, y))
            local link = C_Map.GetUserWaypointHyperlink()
            assert(link == '|cffffff00|H' .. payload .. '|h[' .. MAP_PIN_HYPERLINK .. ']|h|r')
            for _, input in ipairs({link, payload}) do
                local point = C_Map.GetUserWaypointFromHyperlink(input)
                assert(point.uiMapID == id and point.position.x == x and point.position.y == y)
            end
        end
        check(947, .25, .75, 'worldmap:947:2500:7500')
        check(1436, .18, .42, 'worldmap:1436:1800:4200')
        assert(C_Map.GetUserWaypointFromHyperlink('worldmap:947:10001:10') == nil)
        assert(C_Map.GetUserWaypointFromHyperlink('item:6948') == nil)
    "#;
