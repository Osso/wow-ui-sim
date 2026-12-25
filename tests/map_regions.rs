//! Map rectangles and child maps from the client's own `UiMapAssignment` world regions.
//! The rules are in `src/c_api/c_map/map_rects.rs`.
#![cfg(client_map_tables)]

use wow_ui_sim::lua_api::WowLuaEnv;

const AZEROTH: i32 = 947;
const KALIMDOR: i32 = 1414;
const EASTERN_KINGDOMS: i32 = 1415;
const DUN_MOROGH: i32 = 1426;
const ELWYNN_FOREST: i32 = 1429;
const WESTFALL: i32 = 1436;
const STORMWIND: i32 = 1453;

/// `left, right, top, bottom`, calculated from the assignment rows.
const STORMWIND_ON_EASTERN_KINGDOMS: [f64; 4] = if cfg!(feature = "client-wowforever") {
    [0.4056, 0.454961, 0.658912, 0.708273]
} else {
    [0.415314, 0.453504, 0.670973, 0.70917]
};

fn rect_on_map(env: &WowLuaEnv, map: i32, top: i32) -> [f64; 4] {
    let (left, right, top, bottom) = env
        .eval(&format!("return C_Map.GetMapRectOnMap({map}, {top})"))
        .unwrap();
    [left, right, top, bottom]
}

fn map_at(env: &WowLuaEnv, parent: i32, x: f64, y: f64) -> i32 {
    env.eval(&format!(
        "local info = C_Map.GetMapInfoAtPosition({parent}, {x}, {y}) return info and info.mapID or 0"
    ))
    .unwrap()
}

#[test]
fn map_rects_follow_the_world_regions_at_every_level() {
    let env = WowLuaEnv::new().unwrap();
    for (map, top, expected) in [
        (
            ELWYNN_FOREST,
            EASTERN_KINGDOMS,
            [0.410927, 0.50953, 0.656515, 0.755148],
        ),
        (STORMWIND, EASTERN_KINGDOMS, STORMWIND_ON_EASTERN_KINGDOMS),
        // Both continents reach outside their part of the world map: no cut.
        (KALIMDOR, AZEROTH, [-0.185893, 0.634091, 0.067677, 0.887744]),
        (
            EASTERN_KINGDOMS,
            AZEROTH,
            [0.371483, 1.159155, 0.081501, 0.8691],
        ),
        // Two levels: the zone rect placed in the continent rect above.
        (
            ELWYNN_FOREST,
            AZEROTH,
            [0.695159, 0.772826, 0.598572, 0.676255],
        ),
    ] {
        let actual = rect_on_map(&env, map, top);
        for (a, e) in actual.into_iter().zip(expected) {
            assert!((a - e).abs() < 1e-5, "{map} on {top}: {actual:?}");
        }
    }
}

#[test]
fn child_map_is_found_at_the_center_of_its_region() {
    let env = WowLuaEnv::new().unwrap();
    for (parent, child) in [
        (EASTERN_KINGDOMS, DUN_MOROGH),
        (EASTERN_KINGDOMS, ELWYNN_FOREST),
        (EASTERN_KINGDOMS, WESTFALL),
        // The region of the city overlaps Elwynn Forest.
        (EASTERN_KINGDOMS, STORMWIND),
        (AZEROTH, KALIMDOR),
        (AZEROTH, EASTERN_KINGDOMS),
    ] {
        let [left, right, top, bottom] = rect_on_map(&env, child, parent);
        let found = map_at(&env, parent, (left + right) / 2.0, (top + bottom) / 2.0);
        assert_eq!(found, child, "on map {parent}");
    }
    assert_eq!(map_at(&env, EASTERN_KINGDOMS, 0.01, 0.01), 0, "open sea");
}

/// Centers of the explored-area rectangles of Elwynn Forest, on Eastern Kingdoms.
const ELWYNN_AREAS: [(&str, f64, f64); 11] = [
    ("Goldshire", 0.4515, 0.7204),
    ("Forest's Edge", 0.4355, 0.7370),
    ("Fargodeep Mine", 0.4488, 0.7396),
    ("Northshire Valley", 0.4614, 0.6982),
    ("Jerod's Landing", 0.4638, 0.7385),
    ("Tower of Azora", 0.4776, 0.7222),
    ("Brackwell Pumpkin Patch", 0.4774, 0.7348),
    ("Eastvale Logging Camp", 0.4933, 0.7219),
    ("Ridgepoint Tower", 0.4948, 0.7359),
    ("Crystal Lake", 0.4628, 0.7196),
    ("Stone Cairn Lake", 0.4850, 0.7056),
];

#[test]
fn areas_of_elwynn_give_elwynn_and_not_the_nearest_zone_center() {
    let env = WowLuaEnv::new().unwrap();
    for (area, x, y) in ELWYNN_AREAS {
        assert_eq!(
            map_at(&env, EASTERN_KINGDOMS, x, y),
            ELWYNN_FOREST,
            "{area}"
        );
    }
    assert_eq!(map_at(&env, EASTERN_KINGDOMS, 0.4348, 0.6916), STORMWIND);
    // Inside the rectangle of Stormwind, but on the ground of Elwynn Forest.
    assert_eq!(map_at(&env, EASTERN_KINGDOMS, 0.453, 0.708), ELWYNN_FOREST);
}

/// The grid has an area of Stranglethorn Vale and of the Wetlands there, but the world
/// regions of these zones end before the points.
#[test]
fn coast_outside_its_zone_region_gives_the_continent() {
    let env = WowLuaEnv::new().unwrap();
    for (x, y) in [(0.3375, 0.7975), (0.6025, 0.4775)] {
        assert_eq!(map_at(&env, EASTERN_KINGDOMS, x, y), EASTERN_KINGDOMS);
    }
}

#[test]
fn position_on_a_zone_gives_the_zone_or_the_one_beside_it() {
    let env = WowLuaEnv::new().unwrap();
    assert_eq!(map_at(&env, ELWYNN_FOREST, 0.42, 0.65), ELWYNN_FOREST);
    assert_eq!(map_at(&env, ELWYNN_FOREST, 0.2, 0.35), STORMWIND);
    assert_eq!(map_at(&env, ELWYNN_FOREST, 0.1, 0.9), WESTFALL);
}

#[test]
fn ignored_zone_data_gives_nothing_where_the_world_map_has_it() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local at = C_Map.GetMapInfoAtPosition
        assert(select('#', at(1415, 0.4515, 0.7204, true)) == 0)
        assert(at(1415, 0.4515, 0.7204, false).mapID == 1429)
        assert(at(1415, 0.4515, 0.7204, nil).mapID == 1429)
        "#,
    )
    .unwrap();
}

#[test]
fn battleground_without_a_region_has_a_zero_rect_on_azeroth() {
    let env = WowLuaEnv::new().unwrap();
    assert_eq!(rect_on_map(&env, 1460, AZEROTH), [0.0; 4]);
}

#[test]
fn unknown_map_has_no_rect_and_no_art() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        -- Isle of Dorn, a Retail map.
        assert(select('#', C_Map.GetMapRectOnMap(2248, 2248)) == 0)
        assert(select('#', C_Map.GetMapRectOnMap(1429, 2248)) == 0)
        assert(select('#', C_Map.GetMapInfo(2248)) == 0)
        assert(select('#', C_Map.GetMapInfo(0)) == 0)
        assert(C_Map.MapHasArt(2248) == false and C_Map.MapHasArt(1429) == true)
        "#,
    )
    .unwrap();
}
