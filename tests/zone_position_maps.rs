//! `C_Map.GetMapInfoAtPosition` and `GetMapRectOnMap` on the Mists, Retail and PTR exports.
//! Expected values are calculated from `UiMapAssignment` and the zone position grids.
#![cfg(any(feature = "client-mists", feature = "retail-12-1-5"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        function MapAt(map, x, y, ignoreZoneData)
            local info = C_Map.GetMapInfoAtPosition(map, x, y, ignoreZoneData)
            return info and info.mapID or 0
        end
        "#,
    )
    .unwrap();
    env
}

fn map_at(env: &WowLuaEnv, map: i32, (x, y): (f64, f64)) -> i32 {
    env.eval(&format!("return MapAt({map}, {x}, {y})")).unwrap()
}

#[test]
fn grid_gives_the_zone_at_a_continent_position() {
    let env = env();
    let (stormwind, orgrimmar) = if cfg!(feature = "client-mists") {
        ((0.425, 0.727), (0.583, 0.444))
    } else {
        ((0.435, 0.755), (0.583, 0.424))
    };
    for (continent, point, zone) in [
        (13, stormwind, 84),
        (13, (0.475, 0.675), 32),
        (12, (0.589, 0.51), 1),
        (12, orgrimmar, 85),
        (113, (0.688, 0.398), 121),
    ] {
        assert_eq!(
            map_at(&env, continent, point),
            zone,
            "{point:?} on {continent}"
        );
    }
}

/// Zones on continents that are not in `SimState.maps`.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn grid_gives_the_zones_of_later_continents() {
    let env = env();
    for (continent, point, zone) in [
        (101, (0.575, 0.521), 100),
        (424, (0.696, 0.518), 371),
        (2274, (0.724, 0.233), 2248),
        (2274, (0.445, 0.74), 2255),
    ] {
        assert_eq!(
            map_at(&env, continent, point),
            zone,
            "{point:?} on {continent}"
        );
    }
}

/// `SimState.maps` once had other names, types and parents for these maps.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn listed_maps_have_the_details_of_the_ui_map_table() {
    let env = env();
    for (map, expected) in [
        (1, "Durotar:3:12"),
        (27, "Dun Morogh:3:13"),
        (91, "Alterac Valley:6:25"),
        (121, "Zul'Drak:3:113"),
        (1670, "Oribos:4:1550"),
        (2255, "Azj-Kahet:3:2274"),
    ] {
        let details: String = env
            .eval(&format!(
                "local i = C_Map.GetMapInfo({map}); return i.name..':'..i.mapType..':'..i.parentMapID"
            ))
            .unwrap();
        assert_eq!(details, expected);
    }
}

/// Elwynn Forest itself in its center, Deadwind Pass beside it, nothing in an empty cell.
#[test]
fn zone_map_gives_itself_its_neighbor_or_nothing() {
    let env = env();
    assert_eq!(map_at(&env, 37, (0.5, 0.5)), 37);
    assert_eq!(map_at(&env, 37, (0.99, 0.99)), 42);
    assert_eq!(map_at(&env, 12, (0.01, 0.01)), 0);
}

/// The nearest area with a map is Azuremyst Isle, but no world region contains the position.
#[test]
fn position_outside_the_regions_of_its_area_has_no_map() {
    assert_eq!(map_at(&env(), 62, (0.042, 0.458)), 0);
}

/// Quel'Thalas has a smaller scale than Eastern Kingdoms; both contain the position.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn map_with_the_smaller_scale_wins() {
    assert_eq!(map_at(&env(), 13, (0.792, 0.125)), 2537);
}

/// Pandaria has no grid on Mists, the Shadowlands have none on Retail.
#[test]
fn world_without_a_grid_uses_the_rectangles() {
    let env = env();
    let (continent, (x, y), zone) = if cfg!(feature = "client-mists") {
        (424, (0.696, 0.518), 371)
    } else {
        (1550, (0.717, 0.585), 1533)
    };
    let maps: (i32, i32, i32, i32) = env
        .eval(&format!(
            "return MapAt({continent}, {x}, {y}), MapAt({continent}, {x}, {y}, true),
                    MapAt({continent}, 0.01, 0.01), MapAt(13, 0.475, 0.675, true)"
        ))
        .unwrap();
    assert_eq!(maps, (zone, zone, 0, 0));
}

#[test]
fn stormwind_rectangle_comes_from_the_world_regions() {
    let expected = if cfg!(feature = "client-mists") {
        [0.4037, 0.4464, 0.7062, 0.7488]
    } else {
        [0.4139, 0.4556, 0.7342, 0.7760]
    };
    let rect: (f64, f64, f64, f64) = env().eval("return C_Map.GetMapRectOnMap(84, 13)").unwrap();
    for (value, expected) in [rect.0, rect.1, rect.2, rect.3].into_iter().zip(expected) {
        assert!((value - expected).abs() < 1e-3, "{rect:?}");
    }
}
