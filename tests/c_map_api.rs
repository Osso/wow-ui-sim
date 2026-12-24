//! Tests for c_map_api.rs: C_Map, zone text, UiMapPoint, C_DateAndTime, C_Minimap, etc.

use wow_ui_sim::lua_api::WowLuaEnv;

#[path = "c_map_api/texture.rs"]
mod texture;

const DUN_MOROGH: i32 = if cfg!(client_map_tables) { 1426 } else { 1 };
const DEFAULT_MAP: i32 = if cfg!(feature = "client-wowforever") {
    1436
} else if wow_ui_sim::client_profile::ACTIVE.is_vanilla_client() {
    1429
} else {
    2248
};

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.exec(&format!(
        "FIXTURE_DUN_MOROGH={DUN_MOROGH}; FIXTURE_DEFAULT_MAP={DEFAULT_MAP}"
    ))
    .unwrap();
    env
}

fn ui_map_point_env() -> WowLuaEnv {
    let ui = crate::common::blizzard_addon_harness::blizzard_ui_dir();
    let env = crate::common::blizzard_addon_harness::new_blizzard_addon_env(&ui);
    crate::common::blizzard_addon_harness::load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &["Blizzard_ObjectAPI", "Blizzard_SharedXML"],
        &[],
    );
    env
}

// ============================================================================
// C_Map
// ============================================================================

#[test]
fn test_get_area_info() {
    let env = env();
    let name: String = env.eval("return C_Map.GetAreaInfo(1)").unwrap();
    assert_eq!(name, "Dun Morogh");
}

#[test]
fn test_get_area_info_nil_for_unknown() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Map.GetAreaInfo(999999999) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_get_map_info() {
    let env = env();
    let is_table: bool = env
        .eval("return type(C_Map.GetMapInfo(FIXTURE_DUN_MOROGH)) == 'table'")
        .unwrap();
    assert!(is_table);
}

#[test]
fn test_get_map_info_has_name_field() {
    let env = env();
    let name: String = env
        .eval("return C_Map.GetMapInfo(FIXTURE_DUN_MOROGH).name")
        .unwrap();
    assert!(!name.is_empty());
}

#[test]
fn test_get_map_info_has_shadowlands_compat_maps() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        let names: (String, String) = env
            .eval("return C_Map.GetMapInfo(2521).name, C_Map.GetMapInfo(2548).name")
            .unwrap();
        assert_eq!(names, ("Zephras Isle".into(), "Riverglades".into()));
        return;
    }
    if wow_ui_sim::client_profile::ACTIVE.is_vanilla_client() {
        let names: (String, String) = env
            .eval("return C_Map.GetMapInfo(1459).name, C_Map.GetMapInfo(1429).name")
            .unwrap();
        assert_eq!(names, ("Alterac Valley".into(), "Elwynn Forest".into()));
        return;
    }
    let (exiles_reach, oribos): (String, String) = env
        .eval(
            r#"
            return C_Map.GetMapInfo(1409).name,
                   C_Map.GetMapInfo(1670).name
            "#,
        )
        .unwrap();
    assert_eq!(exiles_reach, "Exile's Reach");
    assert_eq!(oribos, "Oribos");
}

#[test]
fn test_get_map_info_world_roots_have_correct_identity() {
    let env = env();
    if cfg!(client_map_tables) {
        let roots: (String, i32, i32, String, i32, i32) = env
            .eval(
                r#"
            local azeroth = C_Map.GetMapInfo(947)
            local eastern = C_Map.GetMapInfo(1415)
            return azeroth.name, azeroth.mapType, azeroth.parentMapID,
                   eastern.name, eastern.mapType, eastern.parentMapID
        "#,
            )
            .unwrap();
        assert_eq!(
            roots,
            ("Azeroth".into(), 1, 0, "Eastern Kingdoms".into(), 2, 947)
        );
        return;
    }
    let roots: (String, i32, i32, String, i32, i32) = env
        .eval(
            r#"
            local cosmic = C_Map.GetMapInfo(946)
            local azeroth = C_Map.GetMapInfo(947)
            return cosmic.name, cosmic.mapType, cosmic.parentMapID,
                   azeroth.name, azeroth.mapType, azeroth.parentMapID
            "#,
        )
        .unwrap();
    assert_eq!(roots, ("Cosmic".into(), 0, 0, "Azeroth".into(), 1, 946));
}

#[cfg(not(client_map_tables))]
#[test]
fn test_get_map_info_answers_unseeded_retail_maps_from_the_ui_map_table() {
    let env = env();
    let (map_id, name, parent_id, map_type): (i32, String, i32, i32) = env
        .eval(
            r#"
            local info = C_Map.GetMapInfo(630)
            return info.mapID, info.name, info.parentMapID, info.mapType
            "#,
        )
        .unwrap();
    assert_eq!(map_id, 630);
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Retail {
        assert_eq!(name, "Azsuna", "UiMap.db2 row, not a placeholder");
        assert_eq!(parent_id, 619, "Broken Isles");
        assert_eq!(map_type, 3, "Zone");
    } else {
        assert_eq!(name, "Map 630");
        assert_eq!(parent_id, 0);
    }
}

#[cfg(not(client_map_tables))]
#[test]
fn test_map_util_finds_unseeded_continent_parent() {
    let env = env();
    if wow_ui_sim::client_profile::ACTIVE != wow_ui_sim::client_profile::ClientProfile::Retail {
        let name: String = env.eval("return C_Map.GetMapInfo(630).name").unwrap();
        assert_eq!(name, "Map 630");
        return;
    }
    let path = wow_ui_sim::client_profile::blizzard_ui_addons_dir()
        .join("Blizzard_FrameXMLUtil/Mainline/MapUtil.lua");
    let source = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    env.exec(&source).expect("execute original MapUtil.lua");
    let maps: (i32, String, i32, String) = env
        .eval(
            r#"
            local continent = MapUtil.GetMapParentInfo(630, 2)
            local city = MapUtil.GetMapParentInfo(2339, 3)
            return continent and continent.mapID or 0, continent and continent.name or '',
                   city and city.mapID or 0, city and city.name or ''
            "#,
        )
        .unwrap();
    assert_eq!(maps, (619, "Broken Isles".into(), 2339, "Dornogal".into()));
}

#[cfg(all(feature = "optional-tests", not(client_map_tables)))]
#[test]
fn test_get_map_info_respects_profile_specific_unknown_map_behavior() {
    let env = env();
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Retail {
        let (known, unknown_is_nil): (bool, bool) = env
            .eval("return type(C_Map.GetMapInfo(1)) == 'table', C_Map.GetMapInfo(9999) == nil")
            .unwrap();
        assert!(known, "known map lookup is the positive control");
        assert!(unknown_is_nil, "unknown Retail maps have no UiMap record");
        return;
    }

    let (map_id, name, parent_id): (i32, String, i32) = env
        .eval(
            r#"
            local info = C_Map.GetMapInfo(9999)
            return info.mapID, info.name, info.parentMapID
            "#,
        )
        .unwrap();
    assert_eq!((map_id, name.as_str(), parent_id), (9999, "Map 9999", 0));
}

/// INFERRED: an ID without a `UiMap` row has no map info, as on Retail.
#[cfg(client_map_tables)]
#[test]
fn test_get_map_info_returns_nothing_for_a_map_of_another_client() {
    let env = env();
    let results: (i32, i32) = env
        .eval("return select('#', C_Map.GetMapInfo(630)), select('#', C_Map.GetMapInfo(9999))")
        .unwrap();
    assert_eq!(results, (0, 0));
}

#[test]
fn test_get_map_info_returns_nil_for_absurd_sentinel_map_ids() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Map.GetMapInfo(999999999) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_get_best_map_for_unit() {
    let env = env();
    let map_id: i32 = env
        .eval(r#"return C_Map.GetBestMapForUnit("player")"#)
        .unwrap();
    assert_eq!(map_id, DEFAULT_MAP, "Default scenario map");
}

#[test]
fn test_get_player_map_position() {
    let env = env();
    let map = if cfg!(client_map_tables) {
        DEFAULT_MAP
    } else {
        DUN_MOROGH
    };
    let is_table: bool = env
        .eval(&format!(
            r#"
        local pos = C_Map.GetPlayerMapPosition({map}, "player")
        return type(pos) == "table" or type(pos) == "userdata"
    "#
        ))
        .unwrap();
    assert!(is_table);
}

#[test]
fn test_get_map_children_info() {
    let env = env();
    let is_table: bool = env
        .eval("return type(C_Map.GetMapChildrenInfo(FIXTURE_DUN_MOROGH)) == 'table'")
        .unwrap();
    assert!(is_table);
}

#[test]
fn test_get_map_world_size() {
    let env = env();
    let (w, h): (f64, f64) = env
        .eval("return C_Map.GetMapWorldSize(FIXTURE_DUN_MOROGH)")
        .unwrap();
    assert!(w > 0.0);
    assert!(h > 0.0);
}

#[test]
fn test_get_world_pos_from_map_pos_returns_instance_and_vector() {
    let env = env();
    let (instance_id, x, y): (i32, f64, f64) = env
        .eval(
            r#"
        local pos = { x = 0.5, y = 0.25, GetXY = function(self) return self.x, self.y end }
        local instanceID, worldPos = C_Map.GetWorldPosFromMapPos(FIXTURE_DEFAULT_MAP, pos)
        local x, y = worldPos:GetXY()
        return instanceID, x, y
    "#,
        )
        .unwrap();

    assert!(instance_id >= 0);
    assert!(x.is_finite());
    assert!(y.is_finite());
}

#[cfg(all(feature = "profile-retail", feature = "retail-12-1-5"))]
#[test]
fn retail_map_assignment_projects_mulgore_center() {
    let env = env();
    let (result_count, instance_id, x, y): (i32, i32, f64, f64) = env
        .eval(
            r#"
            local resultCount = select('#', C_Map.GetWorldPosFromMapPos(7, {x=0.5, y=0.5}))
            assert(resultCount == 2, "Mulgore assignment should return continent and world position")
            local instanceID, worldPos = C_Map.GetWorldPosFromMapPos(7, {x=0.5, y=0.5})
            local x, y = worldPos:GetXY()
            return resultCount, instanceID, x, y
            "#,
        )
        .unwrap();

    assert_eq!(result_count, 2);
    assert_eq!(instance_id, 1, "MapID-to-map-number mapping is INFERRED");
    assert!((x - -1985.4150390625).abs() < 0.01, "{x}");
    assert!((y - -520.830078125).abs() < 0.01, "{y}");
    let outside_count: i32 = env
        .eval("return select('#', C_Map.GetWorldPosFromMapPos(7, {x=-0.01, y=0.5}))")
        .unwrap();
    assert_eq!(
        outside_count, 2,
        "outside assignments use the nearest candidate"
    );
    let missing_map_count: i32 = env
        .eval("return select('#', C_Map.GetWorldPosFromMapPos(999999, {x=0.5, y=0.5}))")
        .unwrap();
    assert_eq!(missing_map_count, 0);
}

#[cfg(all(feature = "profile-retail", feature = "retail-12-1-5"))]
#[test]
fn retail_explicit_map_world_rect_precedes_assignment_catalog() {
    let env = env();
    let mut map = env.state().borrow().maps.get(&84).unwrap().clone();
    map.ui_map_id = 999_999;
    map.name = "Explicit rectangle fixture".into();
    {
        let mut sim = env.state().borrow_mut();
        sim.maps.insert(999_999, map);
        sim.map_world_rects.insert(
            999_999,
            wow_ui_sim::c_api::map_world_coordinates::MapWorldRect {
                continent_id: 42,
                left: -200.0,
                right: 600.0,
                top: 100.0,
                bottom: 500.0,
            },
        );
    }
    let (result_count, continent_id, x, y): (i32, i32, f64, f64) = env
        .eval(
            r#"
            local function capture(...)
                local count = select('#', ...)
                local continentID, position = ...
                if not position then return count, -1, 0, 0 end
                return count, continentID, position.x, position.y
            end
            return capture(C_Map.GetWorldPosFromMapPos(999999, {x=0.25, y=0.75}))
            "#,
        )
        .unwrap();

    assert_eq!(result_count, 2);
    assert_eq!(continent_id, 42);
    assert_eq!((x, y), (0.0, 400.0));
}

#[cfg(all(feature = "profile-retail", feature = "retail-12-1-5"))]
#[test]
fn retail_map_position_truncates_fractional_map_id_toward_zero() {
    let env = env();
    let (result_count, instance_id): (i32, i32) = env
        .eval(
            r#"
            local resultCount = select('#', C_Map.GetWorldPosFromMapPos(7.9, {x=0.5, y=0.5}))
            local instanceID = C_Map.GetWorldPosFromMapPos(7.9, {x=0.5, y=0.5})
            return resultCount, instanceID
            "#,
        )
        .unwrap();

    assert_eq!(result_count, 2);
    assert_eq!(instance_id, 1, "MapID-to-map-number mapping is INFERRED");
}

#[cfg(all(feature = "profile-retail", feature = "retail-12-1-5"))]
#[test]
fn retail_map_position_errors_include_usage_message() {
    let env = env();
    env.eval::<()>(
        r#"
        local usage = "Usage: local continentID, worldPosition = C_Map.GetWorldPosFromMapPos(uiMapID, mapPosition)"
        local function expectUsage(...)
            local ok, message = pcall(C_Map.GetWorldPosFromMapPos, ...)
            assert(not ok, "invalid mapPosition must raise an argument error")
            assert(string.find(tostring(message), usage, 1, true), tostring(message))
        end
        local badMapOK, badMapError = pcall(C_Map.GetWorldPosFromMapPos, "bad", {x=0.5, y=0.5})
        assert(not badMapOK and string.find(tostring(badMapError), usage, 1, true))
        expectUsage(7)
        expectUsage(7, nil)
        expectUsage(7, 42)
        expectUsage(7, {x=0.5})
        expectUsage(7, {x="0.5", y=0.5})
        "#,
    )
    .unwrap();
}

#[cfg(all(feature = "profile-retail", feature = "retail-12-1-5"))]
#[test]
fn retail_map_position_extrapolates_from_nearest_outside_assignment() {
    let env = env();
    let (result_count, instance_id): (i32, i32) = env
        .eval(
            r#"
            local resultCount = select('#', C_Map.GetWorldPosFromMapPos(7, {x=1.5, y=0.5}))
            local instanceID = C_Map.GetWorldPosFromMapPos(7, {x=1.5, y=0.5})
            return resultCount, instanceID
            "#,
        )
        .unwrap();

    assert_eq!(result_count, 2);
    assert_eq!(instance_id, 1, "MapID-to-map-number mapping is INFERRED");
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
const RETAIL_NEGATIVE_MAP_API_PROBE: &str = r#"
    local function capture(...)
        local count = select('#', ...)
        local mapID, position = ...
        if not position then return count, -1, 0, 0 end
        return count, mapID, position.x, position.y
    end
    local center = {capture(C_Map.GetWorldPosFromMapPos(2147, {x=0.5, y=0.5}))}
    local other = {capture(C_Map.GetWorldPosFromMapPos(2147, {x=0.25, y=0.75}))}
    local missingCallSucceeded = pcall(function()
        C_Map.GetWorldPosFromMapPos(1408, {x=0.5, y=0.5})
    end)
    local missingResultCount = select('#', C_Map.GetWorldPosFromMapPos(2311, {x=0.5, y=0.5}))
    return center[1], center[2], center[3], center[4],
        other[1], other[2], other[3], other[4], missingCallSucceeded, missingResultCount
"#;

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
fn retail_negative_map_probe(
    env: &WowLuaEnv,
) -> (i32, i32, f64, f64, i32, i32, f64, f64, bool, i32) {
    env.eval(RETAIL_NEGATIVE_MAP_API_PROBE).unwrap()
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
#[test]
fn retail_negative_map_id_resolution_uses_verified_semantics() {
    let result = retail_negative_map_probe(&env());
    assert_eq!(result.0, 2);
    assert!(u16::try_from(result.1).is_ok());
    assert_ne!((result.2, result.3), (result.6, result.7));
    assert_eq!(result.4, 2);
    assert!(u16::try_from(result.5).is_ok());
    assert!(result.8, "an absent AreaTable row must not raise");
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
#[test]
fn retail_map_2147_inferred_continent_id_compatibility() {
    let result = retail_negative_map_probe(&env());
    assert_eq!(result.0, 2);
    // INFERRED compatibility: R88x does not name the native unsigned-16 field.
    assert_eq!(result.1, 2444, "INFERRED: AreaTable.ContinentID mapping");
    // INFERRED: coordinates use the R88i.41 axis-swapped projection.
    assert!((result.2 - -56.25).abs() < 0.01);
    assert!((result.3 - 602.0996).abs() < 0.01);
    assert_eq!(result.4, 2);
    assert_eq!(result.5, 2444, "INFERRED: AreaTable.ContinentID mapping");
    assert!((result.6 - -4302.085).abs() < 0.01);
    assert!((result.7 - 6970.8496).abs() < 0.01);
    assert_eq!(result.9, 0, "INFERRED: no eligible row returns no values");
}

#[cfg(all(feature = "profile-retail", feature = "retail-12-1-5"))]
#[test]
fn retail_map_assignment_uses_nearest_center_for_overlapping_rows() {
    let env = env();
    let (result_count, instance_id): (i32, i32) = env
        .eval(
            r#"
            local resultCount = select('#', C_Map.GetWorldPosFromMapPos(12, {x=0.3, y=0.2}))
            local instanceID = C_Map.GetWorldPosFromMapPos(12, {x=0.3, y=0.2})
            return resultCount, instanceID
            "#,
        )
        .unwrap();

    assert_eq!(result_count, 2);
    assert_eq!(instance_id, 530, "MapID-to-map-number mapping is INFERRED");
}

#[cfg(all(feature = "profile-retail", feature = "retail-12-1-5"))]
#[test]
fn retail_world_to_map_argument_errors_include_exact_usage() {
    let env = env();
    env.eval::<()>(
        r#"
        local usage = "Usage: local uiMapID, mapPosition = C_Map.GetMapPosFromWorldPos(continentID, worldPosition [, overrideUiMapID])"
        local function expectUsage(...)
            local ok, message = pcall(C_Map.GetMapPosFromWorldPos, ...)
            assert(not ok, "invalid world-to-map arguments must raise an argument error")
            assert(string.find(tostring(message), usage, 1, true), tostring(message))
        end
        expectUsage("bad", {x=0, y=400}, 2248)
        expectUsage(42)
        expectUsage(42, nil, 2248)
        expectUsage(42, 42, 2248)
        expectUsage(42, {x="0", y=400}, 2248)
        expectUsage(42, {x=0, y=400}, "bad")
        "#,
    )
    .unwrap();
}

#[cfg(all(feature = "profile-retail", feature = "retail-12-1-5"))]
#[test]
fn retail_world_to_map_truncates_fractional_ids() {
    let env = env();
    env.state().borrow_mut().map_world_rects.insert(
        2248,
        wow_ui_sim::c_api::map_world_coordinates::MapWorldRect {
            continent_id: 42,
            left: -200.0,
            right: 600.0,
            top: 100.0,
            bottom: 500.0,
        },
    );
    env.eval::<()>(
        r#"
        local id, point = C_Map.GetMapPosFromWorldPos(42.9, {x=0, y=400}, 2248.9)
        assert(id == 2248 and point.x == 0.25 and point.y == 0.75)
        local autoID, autoPoint = C_Map.GetMapPosFromWorldPos(42.9, {x=0, y=400}, nil)
        assert(autoID == 2248 and autoPoint.x == 0.25 and autoPoint.y == 0.75)
        "#,
    )
    .unwrap();
}

#[cfg(all(feature = "profile-retail", feature = "retail-12-1-5"))]
#[test]
fn retail_map_assignment_uses_inferred_swapped_axis_formula() {
    let env = env();
    let (continent_id, x, y): (i32, f64, f64) = env
        .eval(
            r#"
            local continentID, position = C_Map.GetWorldPosFromMapPos(7, {x=0.2, y=0.4})
            local x, y = position:GetXY()
            return continentID, x, y
            "#,
        )
        .unwrap();

    assert_eq!(continent_id, 1);
    assert!(
        (x - -1622.08203125).abs() < 0.01,
        "INFERRED Region_3-to-Region_0 interpolation on map y: {x}"
    );
    assert!(
        (y - 1114.169921875).abs() < 0.01,
        "INFERRED Region_4-to-Region_1 interpolation on map x: {y}"
    );
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
const RETAIL_MAP_PROBE_CENTER: f64 = 0.5;

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
fn retail_map_has_valid_assignment_at_center(ui_map_id: u32) -> bool {
    sim_data_profile::ui_map_assignments::get_ui_map_assignments(ui_map_id).is_some_and(
        |assignments| {
            assignments.iter().any(|assignment| {
                let ui_min_x = f64::from(assignment.ui_min[0]);
                let ui_min_y = f64::from(assignment.ui_min[1]);
                let ui_max_x = f64::from(assignment.ui_max[0]);
                let ui_max_y = f64::from(assignment.ui_max[1]);
                let has_valid_span = ui_max_x - ui_min_x >= f64::from(f32::EPSILON)
                    && ui_max_y - ui_min_y >= f64::from(f32::EPSILON);
                let contains_center = RETAIL_MAP_PROBE_CENTER >= ui_min_x
                    && RETAIL_MAP_PROBE_CENTER <= ui_max_x
                    && RETAIL_MAP_PROBE_CENTER >= ui_min_y
                    && RETAIL_MAP_PROBE_CENTER <= ui_max_y;
                has_valid_span && contains_center && retail_assignment_has_map_number(assignment)
            })
        },
    )
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
fn retail_assignment_has_map_number(
    assignment: &sim_data_profile::ui_map_assignments::UiMapAssignment,
) -> bool {
    assignment.map_id >= 0
        || sim_data_profile::area_table_retail::get_continent_id(assignment.area_id).is_some()
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
fn retail_no_world_zone_ids_below(limit: u32) -> Vec<u32> {
    (1..=limit)
        .filter_map(|ui_map_id| {
            let info = sim_data::ui_maps::get_ui_map(ui_map_id)?;
            if info.map_type != 3 || retail_map_has_valid_assignment_at_center(ui_map_id) {
                return None;
            }
            Some(ui_map_id)
        })
        .collect()
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
fn retail_no_world_map_ids_literal(ui_map_ids: &[u32]) -> String {
    ui_map_ids
        .iter()
        .map(|ui_map_id| format!("[{ui_map_id}] = true"))
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
const RETAIL_ZONE_WORLD_POSITION_PROBE: &str = r##"
    local noWorldMapIDs = { __NO_WORLD_MAP_IDS__ }
    local noWorldMapIDsSeen = {}
    local zoneCount = 0
    local function capture(...)
        return select("#", ...), ...
    end
    for mapID = 1, 3000 do
        local info = C_Map.GetMapInfo(mapID)
        if info then
            assert(info.mapID == mapID, "GetMapInfo returned a constant row for " .. mapID)
            if info.mapType == Enum.UIMapType.Zone then
                zoneCount = zoneCount + 1
                local resultCount, instanceID, worldPosition = capture(
                    C_Map.GetWorldPosFromMapPos(mapID, {x = 0.5, y = 0.5})
                )
                if noWorldMapIDs[mapID] then
                    noWorldMapIDsSeen[mapID] = true
                    assert(resultCount == 0, "no-world Zone returned values for " .. mapID)
                else
                    assert(resultCount == 2, "missing position result for " .. mapID)
                    assert(type(instanceID) == "number", "missing instance for " .. mapID)
                    assert(type(worldPosition) == "table", "missing position for " .. mapID)
                end
            end
        end
    end
    assert(zoneCount > 0, "map lookup returned no Zone records")
    for mapID in pairs(noWorldMapIDs) do
        assert(noWorldMapIDsSeen[mapID], "no-world catalog Zone missing from GetMapInfo: " .. mapID)
    end

    local instanceID, position = C_Map.GetWorldPosFromMapPos(7, {x = 0.5, y = 0.5})
    local x, y = position:GetXY()
    assert(instanceID == 1 and math.abs(x - -1985.4150390625) < 0.01)
    assert(math.abs(y - -520.830078125) < 0.01)
"##;

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
#[test]
fn retail_zone_maps_below_3000_have_world_positions_at_player_login() {
    let env = env();
    let no_world_ids = retail_no_world_zone_ids_below(3000);
    let no_world_map_ids = retail_no_world_map_ids_literal(&no_world_ids);
    let script =
        RETAIL_ZONE_WORLD_POSITION_PROBE.replace("__NO_WORLD_MAP_IDS__", &no_world_map_ids);
    env.fire_event("PLAYER_LOGIN").unwrap();
    env.eval::<()>(&script)
        .expect("every Zone map has a position or a catalog-derived no-world result");
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
#[test]
fn retail_zone_maps_without_assignment_rows_remain_unmapped() {
    let env = env();
    for ui_map_id in [997, 1158, 1523, 2107] {
        let map = sim_data::ui_maps::get_ui_map(ui_map_id).unwrap();
        assert_eq!(map.map_type, 3, "expected Zone map {ui_map_id}");
        assert!(sim_data_profile::ui_map_assignments::get_ui_map_assignments(ui_map_id).is_none());
    }
    env.eval::<()>(
        r#"
        for _, uiMapID in ipairs({997, 1158, 1523, 2107}) do
            assert(select('#', C_Map.GetWorldPosFromMapPos(uiMapID, {x=0.5, y=0.5})) == 0)
        end
        "#,
    )
    .unwrap();
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
const RETAIL_MAP_CHILDREN_PROBE: &str = r#"
    assert(C_Map.GetMapChildrenInfo(9999) == nil, "unknown map children must be absent")

    local pending = {946, 947}
    local nextPending = 1
    local visited = {}
    while nextPending <= #pending do
        local mapID = pending[nextPending]
        nextPending = nextPending + 1
        if not visited[mapID] then
            visited[mapID] = true
            for _, child in ipairs(C_Map.GetMapChildrenInfo(mapID) or {}) do
                local info = C_Map.GetMapInfo(child.mapID)
                assert(info and info.parentMapID == mapID, "non-child row under " .. mapID)
                if not visited[child.mapID] then
                    pending[#pending + 1] = child.mapID
                end
            end
        end
    end
    assert(visited[7], "HBD walk from Cosmic/Azeroth must reach Mulgore")

    local zones = C_Map.GetMapChildrenInfo(946, Enum.UIMapType.Zone, true)
    local otherZones = {}
    local otherContinents = {}
    for _, zone in ipairs(zones) do
        assert(zone.mapType == Enum.UIMapType.Zone and visited[zone.mapID])
        if zone.mapID ~= 7 then
            local parent = C_Map.GetMapInfo(zone.parentMapID)
            while parent and parent.mapType ~= Enum.UIMapType.Continent do
                parent = C_Map.GetMapInfo(parent.parentMapID)
            end
            if parent then
                otherZones[zone.mapID] = true
                otherContinents[parent.mapID] = true
            end
        end
    end
    local zoneCount, continentCount = 0, 0
    for _ in pairs(otherZones) do zoneCount = zoneCount + 1 end
    for _ in pairs(otherContinents) do continentCount = continentCount + 1 end
    assert(zoneCount >= 2, "HBD walk must reach two other distinct Zones")
    assert(continentCount >= 2, "other Zones must cover different continents")
"#;

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
#[test]
fn retail_map_children_info_walks_generated_ui_map_tree() {
    let env = env();
    env.fire_event("PLAYER_LOGIN").unwrap();
    env.eval::<()>(RETAIL_MAP_CHILDREN_PROBE)
        .expect("HBD-style map tree walk covers generated UiMap rows");
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
use std::collections::{HashMap, HashSet};

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
fn retail_map_world_position_map_rows() -> Vec<(u32, u32, u32)> {
    const MAP_ID_LIMIT: u32 = 10_000;
    let mut map_rows = (0..MAP_ID_LIMIT)
        .filter_map(|map_id| {
            sim_data::ui_maps::get_ui_map(map_id)
                .map(|info| (map_id, info.parent_map_id, info.map_type))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        map_rows.len(),
        sim_data::ui_maps::UI_MAP_DB.len(),
        "update MAP_ID_LIMIT if the generated UI map IDs exceed it"
    );
    map_rows.sort_unstable_by_key(|(map_id, _, _)| *map_id);
    map_rows
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
fn retail_map_world_position_hierarchy(
    map_rows: &[(u32, u32, u32)],
) -> (HashMap<u32, Vec<u32>>, HashMap<u32, u32>) {
    let mut children_by_parent = HashMap::<u32, Vec<u32>>::new();
    let mut map_types = HashMap::<u32, u32>::new();
    for &(map_id, parent_map_id, map_type) in map_rows {
        children_by_parent
            .entry(parent_map_id)
            .or_default()
            .push(map_id);
        map_types.insert(map_id, map_type);
    }
    (children_by_parent, map_types)
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
fn retail_map_world_position_zone_expectations(map_rows: &[(u32, u32, u32)]) -> (usize, Vec<u32>) {
    let (children_by_parent, map_types) = retail_map_world_position_hierarchy(map_rows);
    let mut pending = vec![947];
    let mut visited = HashSet::new();
    let mut zone_count = 0;
    let mut no_world_zone_ids = Vec::new();
    while let Some(map_id) = pending.pop() {
        if !visited.insert(map_id) {
            continue;
        }
        if map_types.get(&map_id) == Some(&3) {
            zone_count += 1;
            let has_world_assignment = retail_map_has_valid_assignment_at_center(map_id);
            if !has_world_assignment {
                no_world_zone_ids.push(map_id);
            }
        }
        if let Some(children) = children_by_parent.get(&map_id) {
            pending.extend(children);
        }
    }
    (zone_count, no_world_zone_ids)
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
fn retail_map_world_position_rows_literal(map_rows: &[(u32, u32, u32)]) -> String {
    map_rows
        .iter()
        .map(|(map_id, parent_map_id, map_type)| format!("{{{map_id},{parent_map_id},{map_type}}}"))
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
fn retail_map_world_position_no_world_literal(no_world_zone_ids: &[u32]) -> String {
    no_world_zone_ids
        .iter()
        .map(|map_id| format!("[{map_id}] = true"))
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
fn retail_map_world_position_load_vector2d(env: &WowLuaEnv) {
    let vector_source_path = wow_ui_sim::client_profile::blizzard_ui_addons_dir()
        .join("Blizzard_SharedXML/Vector2D.lua");
    let vector_source = std::fs::read_to_string(&vector_source_path)
        .unwrap_or_else(|error| panic!("read {}: {error}", vector_source_path.display()));
    env.exec(&vector_source)
        .expect("execute original Blizzard Vector2D.lua");
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
const RETAIL_MAP_WORLD_POSITION_TREE_PROBE: &str = r##"
        local mapRows = {__MAP_ROWS__}
        local noWorldMapIDs = {__NO_WORLD_MAP_IDS__}
        local childrenByParent = {}
        local mapTypes = {}
        for _, row in ipairs(mapRows) do
            local mapID, parentMapID, mapType = row[1], row[2], row[3]
            mapTypes[mapID] = mapType
            local children = childrenByParent[parentMapID]
            if not children then
                children = {}
                childrenByParent[parentMapID] = children
            end
            children[#children + 1] = mapID
        end

        for _, children in pairs(childrenByParent) do
            table.sort(children)
        end

        local pending = {947}
        local nextPending = 1
        local visited = {}
        local zoneCount = 0
        local noWorldZoneCount = 0
        while nextPending <= #pending do
            local mapID = pending[nextPending]
            nextPending = nextPending + 1
            if not visited[mapID] then
                visited[mapID] = true
                local info = C_Map.GetMapInfo(mapID)
                assert(info and info.mapID == mapID, "missing map info for " .. mapID)

                if mapTypes[mapID] == 3 then
                    zoneCount = zoneCount + 1
                    local resultCount = select(
                        '#',
                        C_Map.GetWorldPosFromMapPos(mapID, CreateVector2D(0.5, 0.5))
                    )
                    if noWorldMapIDs[mapID] then
                        noWorldZoneCount = noWorldZoneCount + 1
                        assert(
                            resultCount == 0,
                            "unmapped assignment returned values for uiMapID " .. mapID
                        )
                    else
                        assert(
                            resultCount == 2,
                            "GetWorldPosFromMapPos returned no result for uiMapID " .. mapID
                        )
                        local instanceID, worldPos = C_Map.GetWorldPosFromMapPos(
                            mapID,
                            CreateVector2D(0.5, 0.5)
                        )
                        assert(
                            type(instanceID) == "number",
                            "GetWorldPosFromMapPos returned no instance for uiMapID " .. mapID
                        )
                        assert(
                            type(worldPos) == "table"
                                and type(worldPos.x) == "number"
                                and type(worldPos.y) == "number",
                            "GetWorldPosFromMapPos returned no vector for uiMapID " .. mapID
                        )
                    end
                end

                local children = childrenByParent[mapID] or {}
                for index = 1, #children do
                    pending[#pending + 1] = children[index]
                end
            end
        end
        assert(zoneCount == __ZONE_COUNT__, "probe did not visit every Zone below Azeroth")
        assert(
            noWorldZoneCount == __NO_WORLD_ZONE_COUNT__,
            "probe did not visit every Zone without a world assignment"
        )
        assert(visited[7], "Mulgore (uiMapID 7) must be reachable from Azeroth")
        "##;

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
fn retail_map_world_position_probe_script(
    map_rows: &str,
    no_world_map_ids: &str,
    zone_count: usize,
    no_world_zone_count: usize,
) -> String {
    RETAIL_MAP_WORLD_POSITION_TREE_PROBE
        .replace("__MAP_ROWS__", map_rows)
        .replace("__NO_WORLD_MAP_IDS__", no_world_map_ids)
        .replace("__ZONE_COUNT__", &zone_count.to_string())
        .replace("__NO_WORLD_ZONE_COUNT__", &no_world_zone_count.to_string())
}

#[cfg(all(
    feature = "optional-tests",
    feature = "profile-retail",
    feature = "retail-12-1-5"
))]
#[test]
fn retail_map_world_position_probe_covers_zone_maps_under_azeroth() {
    let env = env();
    let map_rows = retail_map_world_position_map_rows();
    let (zone_count, no_world_zone_ids) = retail_map_world_position_zone_expectations(&map_rows);
    let no_world_zone_count = no_world_zone_ids.len();
    let no_world_map_ids = retail_map_world_position_no_world_literal(&no_world_zone_ids);
    let map_rows = retail_map_world_position_rows_literal(&map_rows);
    retail_map_world_position_load_vector2d(&env);
    let script = retail_map_world_position_probe_script(
        &map_rows,
        &no_world_map_ids,
        zone_count,
        no_world_zone_count,
    );
    env.eval::<()>(&script)
        .expect("run HBD-style Retail map-position probe");
}

// ============================================================================
// Map art layer textures (world map tile rendering)
// ============================================================================

#[test]
fn test_get_map_art_layers_uses_current_map_for_nil_map_id() {
    let env = env();
    let has_layer: bool = env
        .eval("return type((C_Map.GetMapArtLayers(nil) or {})[1]) == 'table'")
        .unwrap();
    assert!(has_layer);
}

#[test]
fn test_get_map_art_layer_textures_returns_filedata_ids() {
    let env = env();
    // GetMapArtLayerTextures must return a table of fileDataIDs for map tiles.
    // The detail layer code indexes into this table (1..numTiles) and passes
    // each value to SetTexture(). Without valid fileDataIDs, map tiles are blank.
    let count: i32 = env
        .eval(
            r#"
        local mapID = C_Map.GetCurrentMapID()
        local textures = C_Map.GetMapArtLayerTextures(mapID, 1)
        if type(textures) ~= "table" then return 0 end
        local n = 0
        for _ in pairs(textures) do n = n + 1 end
        return n
    "#,
        )
        .unwrap();
    assert!(
        count > 0,
        "GetMapArtLayerTextures should return at least one fileDataID for default map"
    );
}

#[test]
fn test_get_map_art_layer_textures_count_matches_grid() {
    let env = env();
    // The number of textures must equal ceil(layerHeight/tileHeight) * ceil(layerWidth/tileWidth)
    let matches: bool = env
        .eval(
            r#"
        local mapID = C_Map.GetCurrentMapID()
        local layers = C_Map.GetMapArtLayers(mapID)
        local layerInfo = layers[1]
        local numRows = math.ceil(layerInfo.layerHeight / layerInfo.tileHeight)
        local numCols = math.ceil(layerInfo.layerWidth / layerInfo.tileWidth)
        local expected = numRows * numCols

        local textures = C_Map.GetMapArtLayerTextures(mapID, 1)
        local actual = 0
        for _ in pairs(textures) do actual = actual + 1 end
        return actual == expected
    "#,
        )
        .unwrap();
    assert!(
        matches,
        "Texture count must match tile grid dimensions from GetMapArtLayers"
    );
}

#[test]
fn test_get_map_art_layer_textures_values_are_numbers() {
    let env = env();
    // Each value should be a numeric fileDataID
    let all_numbers: bool = env
        .eval(
            r#"
        local mapID = C_Map.GetCurrentMapID()
        local textures = C_Map.GetMapArtLayerTextures(mapID, 1)
        for k, v in pairs(textures) do
            if type(v) ~= "number" or v <= 0 then return false end
        end
        return true
    "#,
        )
        .unwrap();
    assert!(
        all_numbers,
        "All texture entries should be positive numeric fileDataIDs"
    );
}

#[test]
fn test_get_map_art_id_returns_nonzero() {
    let env = env();
    let art_id: i32 = env
        .eval("return C_Map.GetMapArtID(C_Map.GetCurrentMapID())")
        .unwrap();
    assert!(
        art_id > 0,
        "GetMapArtID should return a non-zero art ID for the current map"
    );
}

#[test]
fn test_get_map_art_background_atlas_returns_world_map_tile_background() {
    let env = env();
    let atlas: String = env
        .eval("return C_Map.GetMapArtBackgroundAtlas(C_Map.GetCurrentMapID())")
        .unwrap();
    assert_eq!(
        atlas, "AdventureMap_TileBg",
        "map art background should use the shared tiled world map atlas"
    );
}

// ============================================================================
// Zone text functions
// ============================================================================

#[test]
fn test_get_real_zone_text() {
    let env = env();
    let zone: String = env.eval("return GetRealZoneText()").unwrap();
    assert!(!zone.is_empty());
}

#[test]
fn test_get_zone_text() {
    let env = env();
    let zone: String = env.eval("return GetZoneText()").unwrap();
    assert!(!zone.is_empty());
}

#[test]
fn test_get_sub_zone_text() {
    let env = env();
    let zone: String = env.eval("return GetSubZoneText()").unwrap();
    assert!(!zone.is_empty());
}

#[test]
fn test_get_minimap_zone_text() {
    let env = env();
    let zone: String = env.eval("return GetMinimapZoneText()").unwrap();
    assert!(!zone.is_empty());
}

// ============================================================================
// UiMapPoint
// ============================================================================

#[test]
fn test_ui_map_point_create_from_vector() {
    let env = ui_map_point_env();
    env.exec(
        r#"
        local pos = {x = 0.5, y = 0.5, GetXY = function(self) return self.x, self.y end}
        local point = UiMapPoint.CreateFromVector2D(1, pos)
        assert(point ~= nil, "Should create a map point")
        assert(point.uiMapID == 1, "Map ID should be 1")
    "#,
    )
    .unwrap();
}

#[test]
fn test_ui_map_point_create_from_coordinates() {
    let env = ui_map_point_env();
    env.exec(
        r#"
        local point = UiMapPoint.CreateFromCoordinates(2, 0.3, 0.7)
        assert(point.uiMapID == 2)
    "#,
    )
    .unwrap();
}

// ============================================================================
// C_DateAndTime
// ============================================================================

#[test]
fn test_get_current_calendar_time() {
    let env = env();
    let is_table: bool = env
        .eval("return type(C_DateAndTime.GetCurrentCalendarTime()) == 'table'")
        .unwrap();
    assert!(is_table);
}

#[test]
fn test_get_calendar_time_from_microsecond_epoch_is_bounded() {
    let env = env();
    let (year, month, day, hour, minute): (i32, i32, i32, i32, i32) = env
        .eval(
            r#"
            local time = C_DateAndTime.GetCalendarTimeFromEpoch(1700000360000000)
            return time.year, time.month, time.monthDay, time.hour, time.minute
            "#,
        )
        .unwrap();

    if cfg!(any(
        feature = "client-retail",
        feature = "client-wowforever"
    )) {
        assert_eq!((year, month, day, hour, minute), (2023, 11, 14, 22, 19));
    } else {
        assert_eq!(year, 2026);
        assert_eq!(month, 4);
        assert!((14..=43).contains(&day));
        assert!((0..24).contains(&hour));
        assert!((0..60).contains(&minute));
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_club_finder_application_expiration_uses_supplied_server_time() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &["Blizzard_Communities"],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_Communities"));
            let days: (i32, i32) = env
                .eval(
                    r#"
                local applicationTime = 1700000000
                A_Admin.SetDateAndTimeObservation(1700086400, 0)
                local first = ClubFinderGetClubApplicationExpirationTime(applicationTime)
                A_Admin.SetDateAndTimeObservation(1700259200, 0)
                return first, ClubFinderGetClubApplicationExpirationTime(applicationTime)
            "#,
                )
                .expect("original Club Finder expiration calculation");
            assert_eq!(days, (6, 4));
        },
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn supplied_epoch_offset_and_civil_arithmetic_cross_months_and_years() {
    env()
        .exec(
            r#"
        A_Admin.SetDateAndTimeObservation(0, 120)
        local date = C_DateAndTime.GetCalendarTimeFromEpoch(1700000360000000)
        assert(date.year == 2023 and date.month == 11 and date.monthDay == 15)
        assert(date.hour == 0 and date.minute == 19 and date.weekday == 4)
        local base = {year=2024, month=3, monthDay=1, weekday=6, hour=0, minute=0}
        local previous = C_DateAndTime.AdjustTimeByMinutes(base, -1)
        assert(previous.year == 2024 and previous.month == 2 and previous.monthDay == 29)
        assert(previous.hour == 23 and previous.minute == 59 and previous.weekday == 5)
        local yearEnd = {year=2024, month=12, monthDay=31, weekday=3, hour=12, minute=3}
        local next = C_DateAndTime.AdjustTimeByDays(yearEnd, 1)
        assert(next.year == 2025 and next.month == 1 and next.monthDay == 1)
        assert(next.hour == 12 and next.minute == 3 and next.weekday == 4)
        A_Admin.SetDateAndTimeObservation(0, -60)
        local earlier = C_DateAndTime.GetCalendarTimeFromEpoch(1700000360000000)
        assert(earlier.monthDay == 14 and earlier.hour == 21 and earlier.minute == 19)
    "#,
        )
        .expect("calendar arithmetic uses supplied offset and Gregorian boundaries");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn invalid_clock_observations_preserve_both_supplied_values() {
    env()
        .exec(
            r#"
        A_Admin.SetDateAndTimeObservation(1700000360, 120)
        assert(not pcall(A_Admin.SetDateAndTimeObservation, -1, 0))
        assert(not pcall(A_Admin.SetDateAndTimeObservation, 1700000000, 1441))
        assert(not pcall(A_Admin.SetDateAndTimeObservation, 1700000000, 0.5))
        assert(C_DateAndTime.GetServerTimeLocal() == 1700000360)
        local date = C_DateAndTime.GetCalendarTimeFromEpoch(1700000360000000)
        assert(date.monthDay == 15 and date.hour == 0 and date.minute == 19)
    "#,
        )
        .expect("invalid host observations must not modify the clock");
}

#[test]
fn test_adjust_time_by_minutes_crosses_day_boundaries() {
    let env = env();
    let (previous_day, previous_hour, previous_minute, next_day, next_hour, next_minute): (
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
    ) = env
        .eval(
            r#"
            local base = C_DateAndTime.GetCurrentCalendarTime()
            local previous = C_DateAndTime.AdjustTimeByMinutes(base, -13 * 60)
            local next = C_DateAndTime.AdjustTimeByMinutes(base, 13 * 60)
            return previous.monthDay, previous.hour, previous.minute,
                next.monthDay, next.hour, next.minute
            "#,
        )
        .unwrap();

    assert_eq!(previous_day, 13);
    assert_eq!(previous_hour, 23);
    assert_eq!(previous_minute, 0);
    assert_eq!(next_day, 15);
    assert_eq!(next_hour, 1);
    assert_eq!(next_minute, 0);
}

#[test]
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn test_get_club_calendar_events_defaults_empty() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
            local events = C_Calendar.GetClubCalendarEvents(
                "guild-0",
                C_DateAndTime.GetCurrentCalendarTime(),
                C_DateAndTime.GetCurrentCalendarTime()
            )
            return #events
            "#,
        )
        .unwrap();

    assert_eq!(count, 0);
}

#[test]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn test_get_club_calendar_events_filters_supplied_records() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.SetCalendarClubEvents([=[
                [{"eventId":"event-3","clubId":"guild-1","title":"March 3",
                  "startTime":{"year":2026,"month":3,"monthDay":3,"hour":10,"minute":0}},
                 {"eventId":"event-4","clubId":"guild-1","title":"March 4",
                  "startTime":{"year":2026,"month":3,"monthDay":4,"hour":10,"minute":0}}]
            ]=])
            local function get(day)
                return C_Calendar.GetClubCalendarEvents(
                    "guild-1",
                    {year=2026, month=3, monthDay=day, hour=0, minute=0},
                    {year=2026, month=3, monthDay=day, hour=23, minute=59}
                )
            end
            local third, fourth = get(3), get(4)
            return #third .. ":" .. third[1].title .. "/" .. #fourth .. ":" .. fourth[1].title
            "#,
        )
        .expect("club calendar queries should use supplied records");

    assert_eq!(result, "1:March 3/1:March 4");
}

#[test]
fn test_get_server_time_local() {
    let env = env();
    let time: i32 = env
        .eval("return C_DateAndTime.GetServerTimeLocal()")
        .unwrap();
    assert_eq!(time, 0);
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_get_seconds_until_daily_reset() {
    let env = env();
    let secs: i32 = env
        .eval("return C_DateAndTime.GetSecondsUntilDailyReset()")
        .unwrap();
    assert_eq!(secs, 86400);
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_get_seconds_until_weekly_reset() {
    let env = env();
    let secs: i32 = env
        .eval("return C_DateAndTime.GetSecondsUntilWeeklyReset()")
        .unwrap();
    assert_eq!(secs, 604800);
}

// ============================================================================
// C_Minimap
// ============================================================================

#[test]
fn test_minimap_is_inside_quest_blob() {
    let env = env();
    let val: bool = env
        .eval("return C_Minimap.IsInsideQuestBlob(1, 0.5, 0.5)")
        .unwrap();
    assert!(!val);
}

#[test]
fn test_minimap_get_view_radius() {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    let env = env();
    let radius: f64 = env.eval("return C_Minimap.GetViewRadius()").unwrap();
    assert!(radius > 0.0);
    match ACTIVE {
        // WM77: static rows follow any dynamic spell entries and have no spellID.
        ClientProfile::WowForever => env
            .exec(&format!(
                "local minCount, maxCount = 23, 25\n{TRACKING_ROWS_PROBE}"
            ))
            .unwrap(),
        // R88f.F.13 (VERIFIED Retail 12.1.5): the count adds 22 static rows to the
        // dynamic spell count. Row 1 follows the INFERRED R88dp table (87cfb2f0be).
        // PTR 70493 shares the retail static rows (INFERRED).
        ClientProfile::Retail | ClientProfile::Ptr => env
            .exec(&format!(
                "local minCount, maxCount = 22, math.huge\n{TRACKING_ROWS_PROBE}"
            ))
            .unwrap(),
        _ => assert_untracked_minimap_defaults(&env),
    }
}

const TRACKING_ROWS_PROBE: &str = r#"
    local count = C_Minimap.GetNumTrackingTypes()
    assert(count >= minCount and count <= maxCount)
    local info = C_Minimap.GetTrackingInfo(1)
    local filter = C_Minimap.GetTrackingFilter(1)
    assert(info.type == 'other' and info.texture == 136452)
    assert(info.subType == 2 and info.spellID == nil)
    assert(filter.filterID == 1 and filter.spellID == nil)
    assert(C_Minimap.GetTrackingInfo(count + 1) == nil)
    local invalid = C_Minimap.GetTrackingFilter(count + 1)
    assert(invalid.filterID == nil and invalid.spellID == nil)
"#;

fn assert_untracked_minimap_defaults(env: &WowLuaEnv) {
    let (count, info_is_nil, filter_id, spell_id): (i32, bool, i32, i32) = env
        .eval(
            r#"
            local filter = C_Minimap.GetTrackingFilter()
            return C_Minimap.GetNumTrackingTypes(), C_Minimap.GetTrackingInfo(1) == nil,
                   filter.filterID, filter.spellID
            "#,
        )
        .unwrap();
    assert_eq!((count, info_is_nil, filter_id, spell_id), (0, true, 0, 0));
}

#[test]
fn test_objective_tracker_quest_blob_observation() {
    use crate::common::blizzard_addon_harness::{
        blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
    };
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    use wow_ui_sim::loader::find_toc_file;
    use wow_ui_sim::screen::ScreenKind;
    use wow_ui_sim::toc::TocFile;

    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return;
    }
    let ui = blizzard_ui_dir();
    let toc =
        TocFile::from_file(&find_toc_file(&ui.join("Blizzard_ObjectiveTracker")).unwrap()).unwrap();
    assert!(toc.allows_screen(ScreenKind::Game));
    assert!(!toc.is_game_type_restricted());
    assert!(
        toc.files
            .iter()
            .any(|file| file == "Blizzard_ObjectiveTrackerShared.lua")
    );
    let env = new_blizzard_addon_env(&ui);
    let loaded =
        load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_ObjectiveTracker"], &[]);
    assert!(
        loaded
            .iter()
            .any(|name| name == "Blizzard_ObjectiveTracker")
    );
    env.exec(
        r#"
        local method = QuestObjectiveItemButtonMixin.CheckUpdateInsideBlob
        local info = debug.getinfo(method, 'S')
        assert(info.source:gsub('\\', '/'):find('Blizzard_ObjectiveTrackerShared.lua', 1, true))
        local button = {
            GetAttribute = function(_, key) assert(key == 'questID'); return 701 end,
            UpdateInsideBlob = function(self, id, inside) self.id, self.inside = id, inside end,
        }
        A_Admin.SetMinimapQuestBlobInside(701, false)
        method(button)
        assert(button.id == 701 and button.inside == false)
        A_Admin.SetMinimapQuestBlobInside(701, true)
        method(button)
        assert(button.id == 701 and button.inside == true)
    "#,
    )
    .unwrap();
}

// ============================================================================
// C_Navigation
// ============================================================================

#[test]
fn test_navigation_get_frame_nil() {
    let env = env();
    let is_nil: bool = env.eval("return C_Navigation.GetFrame() == nil").unwrap();
    assert!(is_nil);
}

#[test]
fn test_navigation_get_distance() {
    let env = env();
    let dist: f64 = env.eval("return C_Navigation.GetDistance()").unwrap();
    assert_eq!(dist, 0.0);
}

// ============================================================================
// C_MapExplorationInfo
// ============================================================================

#[test]
fn test_get_explored_area_ids() {
    let env = env();
    let is_table: bool = env
        .eval("return type(C_MapExplorationInfo.GetExploredAreaIDsAtPosition(1, {})) == 'table'")
        .unwrap();
    assert!(is_table);
}

#[test]
fn test_get_explored_area_ids_follow_real_overlay_positions() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        env.exec(
            r#"
            assert(C_Map.GetCurrentMapID()==1436)
            local function at(x,y)
                return C_MapExplorationInfo.GetExploredAreaIDsAtPosition(1436,{x=x/1002,y=y/668})
            end
            local left,right,gap=at(382.5,350),at(635,485),at(50,35)
            assert(#left==1 and left[1]==219)
            assert(#right==1 and right[1]==922)
            assert(#gap==0)
        "#,
        )
        .unwrap();
        return;
    }
    let (left_count, right_count, gap_count): (i32, i32, i32) = env
        .eval(
            r#"
        local mapID = C_Map.GetCurrentMapID()
        local overlays = C_MapExplorationInfo.GetExploredMapTextures(mapID)
        assert(type(overlays) == "table" and #overlays > 0, "expected explored overlays on the default map")

        local leftOverlay
        local rightOverlay
        for _, overlay in ipairs(overlays) do
            local center = overlay.offsetX + (overlay.textureWidth / 2)
            if not leftOverlay or center < leftOverlay.offsetX + (leftOverlay.textureWidth / 2) then
                leftOverlay = overlay
            end
            if not rightOverlay or center > rightOverlay.offsetX + (rightOverlay.textureWidth / 2) then
                rightOverlay = overlay
            end
        end

        local layer = C_Map.GetMapArtLayers(mapID)[1]
        local leftSampleX = (leftOverlay.offsetX + (leftOverlay.textureWidth / 2)) / layer.layerWidth
        local leftSampleY = (leftOverlay.offsetY + (leftOverlay.textureHeight / 2)) / layer.layerHeight
        local rightSampleX = (rightOverlay.offsetX + (rightOverlay.textureWidth / 2)) / layer.layerWidth
        local rightSampleY = (rightOverlay.offsetY + (rightOverlay.textureHeight / 2)) / layer.layerHeight

        local function count(list)
            if type(list) ~= "table" then
                return -1
            end

            local n = 0
            for _ in ipairs(list) do
                n = n + 1
            end
            return n
        end

        local left = C_MapExplorationInfo.GetExploredAreaIDsAtPosition(mapID, { x = leftSampleX, y = leftSampleY })
        local right = C_MapExplorationInfo.GetExploredAreaIDsAtPosition(mapID, { x = rightSampleX, y = rightSampleY })
        local gap = C_MapExplorationInfo.GetExploredAreaIDsAtPosition(mapID, { x = 0.05, y = 0.05 })
        return count(left), count(right), count(gap)
    "#,
        )
        .unwrap();

    assert!(
        left_count > 0,
        "left-side explored overlays should report area IDs for the default map"
    );
    assert!(
        right_count > 0,
        "right-side explored overlays should also report area IDs for the default map"
    );
    assert_eq!(
        gap_count, 0,
        "a known empty corner should remain unexplored"
    );
}

#[test]
fn test_get_explored_area_ids_leave_one_current_map_sub_zone_unexplored() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        env.exec(r#"
            local mapID=C_Map.GetCurrentMapID(); assert(mapID==1436)
            local hidden=C_MapExplorationInfo.GetExploredAreaIDsAtPosition(mapID,{x=320/1002,y=575/668})
            local nearby=C_MapExplorationInfo.GetExploredAreaIDsAtPosition(mapID,{x=470/1002,y=527/668})
            assert(#hidden==0)
            assert(#nearby==1 and nearby[1]==920)
        "#).unwrap();
        return;
    }
    let (seeded_unexplored_count, nearby_count): (i32, i32) = env
        .eval(
            r#"
        local mapID = C_Map.GetCurrentMapID()
        local layer = C_Map.GetMapArtLayers(mapID)[1]

        local function count(list)
            local n = 0
            for _ in ipairs(list or {}) do
                n = n + 1
            end
            return n
        end

        local seededUnexploredX = (2359 + (1095 / 2)) / layer.layerWidth
        local seededUnexploredY = (223 + (784 / 2)) / layer.layerHeight
        local nearbyX = (967 + (1409 / 2)) / layer.layerWidth
        local nearbyY = (558 + (1002 / 2)) / layer.layerHeight

        local seededUnexplored = C_MapExplorationInfo.GetExploredAreaIDsAtPosition(mapID, { x = seededUnexploredX, y = seededUnexploredY })
        local nearby = C_MapExplorationInfo.GetExploredAreaIDsAtPosition(mapID, { x = nearbyX, y = nearbyY })
        return count(seededUnexplored), count(nearby)
    "#,
        )
        .unwrap();

    assert_eq!(
        seeded_unexplored_count, 0,
        "the seeded current-map sub-zone should remain unexplored"
    );
    assert!(
        nearby_count > 0,
        "neighboring current-map overlays should still remain explored"
    );
}

#[test]
fn test_get_explored_map_textures() {
    let env = env();
    let is_table: bool = env
        .eval("return type(C_MapExplorationInfo.GetExploredMapTextures(1)) == 'table'")
        .unwrap();
    assert!(is_table);
}

#[test]
fn test_get_explored_map_textures_return_real_irregular_overlays_for_current_map() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        env.exec(r#"
            local mapID=C_Map.GetCurrentMapID(); assert(mapID==1436)
            local overlays=C_MapExplorationInfo.GetExploredMapTextures(mapID)
            assert(type(overlays)=='table' and #overlays==13)
            local first, second, minX,maxX,minY,maxY=nil,nil,1002,0,668,0
            for _,o in ipairs(overlays) do
                assert(#o.fileDataIDs>0 and o.fileDataIDs[1]>0)
                if o.fileDataIDs[1]==8067794 then first=o end
                if o.fileDataIDs[1]==8067816 then second=o end
                minX=math.min(minX,o.offsetX); maxX=math.max(maxX,o.offsetX+o.textureWidth)
                minY=math.min(minY,o.offsetY); maxY=math.max(maxY,o.offsetY+o.textureHeight)
            end
            assert(first and #first.fileDataIDs==2 and first.fileDataIDs[2]==8067795 and first.textureWidth==320 and first.offsetX==204)
            assert(second and #second.fileDataIDs==2 and second.fileDataIDs[2]==8067817 and second.textureWidth==288 and second.offsetX==523)
            assert(minX==204 and maxX==811 and minY==0 and maxY==668)
        "#).unwrap();
        return;
    }
    let matches_expected_overlay: bool = env
        .eval(
            r#"
        local mapID = C_Map.GetCurrentMapID()
        local layer = C_Map.GetMapArtLayers(mapID)[1]
        local explored = C_MapExplorationInfo.GetExploredMapTextures(mapID)
        if type(explored) ~= "table" or #explored == 0 then
            return false
        end

        local minLeft = 1
        local maxRight = 0
        local minTop = 1
        local maxBottom = 0
        local overlayCount = 0
        local hasMultiTileOverlay = false
        local hasAreaTexture = false

        for _, overlay in ipairs(explored) do
            overlayCount = overlayCount + 1
            local fileCount = 0
            for _, fileDataID in ipairs(overlay.fileDataIDs or {}) do
                fileCount = fileCount + 1
                if fileDataID > 0 then
                    hasAreaTexture = true
                end
            end

            if fileCount > 1 then
                hasMultiTileOverlay = true
            end

            local left = overlay.offsetX / layer.layerWidth
            local right = (overlay.offsetX + overlay.textureWidth) / layer.layerWidth
            local top = overlay.offsetY / layer.layerHeight
            local bottom = (overlay.offsetY + overlay.textureHeight) / layer.layerHeight
            minLeft = math.min(minLeft, left)
            maxRight = math.max(maxRight, right)
            minTop = math.min(minTop, top)
            maxBottom = math.max(maxBottom, bottom)
        end

        return overlayCount > 1
            and hasMultiTileOverlay
            and hasAreaTexture
            and minLeft < 0.10
            and maxRight > 0.90
            and minTop < 0.05
            and maxBottom > 0.95
    "#,
        )
        .unwrap();
    assert!(
        matches_expected_overlay,
        "GetExploredMapTextures should expose the real irregular explored-area overlays for the current map"
    );
}

#[test]
fn test_c_fog_of_war_returns_nil_for_current_map_without_fog_data() {
    let env = env();
    let (fog_id, background, mask, scalar): (Option<i32>, Option<String>, Option<String>, f64) =
        env.eval(
            r#"
            local mapID = C_Map.GetCurrentMapID()
            local fogID = C_FogOfWar.GetFogOfWarForMap(mapID)
            local info = C_FogOfWar.GetFogOfWarInfo(fogID)
            return fogID, info.backgroundAtlas, info.maskAtlas, info.maskScalar
        "#,
        )
        .unwrap();
    assert_eq!(
        fog_id, None,
        "current map should not invent a fog-of-war ID when DB data has no entry"
    );
    assert_eq!(background, None);
    assert_eq!(mask, None);
    assert!((scalar - 1.0).abs() < f64::EPSILON);
}

#[test]
fn test_c_fog_of_war_returns_nil_for_unknown_map() {
    let env = env();
    let has_no_fog: bool = env
        .eval("return C_FogOfWar.GetFogOfWarForMap(-1) == nil")
        .unwrap();
    assert!(has_no_fog, "unknown maps should not invent fog IDs");
}

// ============================================================================
// C_TaxiMap
// ============================================================================

#[test]
fn test_get_all_taxi_nodes() {
    let env = env();
    let count: i32 = env.eval("return #C_TaxiMap.GetAllTaxiNodes(1)").unwrap();
    assert_eq!(count, 0);
}

#[test]
fn test_get_taxi_nodes_for_map() {
    let env = env();
    let count: i32 = env.eval("return #C_TaxiMap.GetTaxiNodesForMap(1)").unwrap();
    assert_eq!(count, 0);
}

#[test]
fn test_should_map_show_taxi_nodes() {
    let env = env();
    let val: bool = env
        .eval("return C_TaxiMap.ShouldMapShowTaxiNodes(FIXTURE_DUN_MOROGH)")
        .unwrap();
    assert!(val);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn test_should_map_show_taxi_nodes_uses_map_type() {
    let env = env();
    let observed: (bool, bool, bool) = env
        .eval(
            "return C_Map.GetMapInfo(FIXTURE_DUN_MOROGH).mapType == Enum.UIMapType.Zone, \
                    C_TaxiMap.ShouldMapShowTaxiNodes(FIXTURE_DUN_MOROGH), \
                    C_TaxiMap.ShouldMapShowTaxiNodes(9999)",
        )
        .unwrap();
    assert_eq!(observed, (true, true, false));
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn test_taxi_map_queries_return_supplied_nodes_by_map() {
    let env = env();
    let observed: (i32, String, i32, i32, i32, String, String, i32, bool, i32) = env
        .eval(
            r#"
            A_Admin.SetTaxiMapNodes({
                { mapID=1, nodeID=101, name="Zone Node", atlasName="TaxiNode", textureKit="", faction=0,
                  x=0.25, y=0.75, state=2, slotIndex=1, isUndiscovered=false,
                  useSpecialIcon=false, isMapLayerTransition=false },
                { mapID=9999, nodeID=102, name="Unknown Node", atlasName="OtherTaxiNode", textureKit="", faction=1,
                  x=0.5, y=0.5, state=1, slotIndex=2, isUndiscovered=true,
                  useSpecialIcon=true, isMapLayerTransition=true },
            })
            local allNodes = C_TaxiMap.GetAllTaxiNodes(1)
            local otherMapNodes = C_TaxiMap.GetTaxiNodesForMap(9999)
            return #allNodes, allNodes[1].name, allNodes[1].state, allNodes[1].slotIndex,
                   #otherMapNodes, otherMapNodes[1].name, otherMapNodes[1].atlasName,
                   otherMapNodes[1].faction, otherMapNodes[1].isUndiscovered,
                   #C_TaxiMap.GetTaxiNodesForMap(7777)
            "#,
        )
        .unwrap();
    assert_eq!(
        observed,
        (
            1,
            "Zone Node".into(),
            2,
            1,
            1,
            "Unknown Node".into(),
            "TaxiNode_Undiscovered".into(),
            1,
            true,
            0
        )
    );
}

#[test]
fn test_is_visible_ignores_alpha() {
    // Reproduces the world map blank canvas bug:
    // The detail layer sets alpha=0 while waiting for textures to load,
    // then relies on OnUpdate to detect loading is complete and set alpha=1.
    // But is_ancestor_visible (used by fire_on_update to filter frames)
    // checks effective_alpha > 0, creating a deadlock: OnUpdate can't fire
    // because alpha=0, and alpha can't become 1 because OnUpdate can't fire.
    //
    // WoW's IsVisible() only checks the shown/hidden state, not alpha.
    // A frame with alpha=0 is still "visible" and should receive OnUpdate.
    let env = env();
    let visible: bool = env
        .eval(
            r#"
        UIParent:Show()
        local f = CreateFrame("Frame", nil, UIParent)
        f:Show()
        f:SetAlpha(0)
        return f:IsVisible()
    "#,
        )
        .unwrap();
    assert!(
        visible,
        "IsVisible should return true for a shown frame with alpha=0 (alpha != visibility)"
    );
}
