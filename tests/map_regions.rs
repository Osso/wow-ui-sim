//! Map rectangles and child maps from the client's own `UiMapAssignment` world regions.
#![cfg(client_map_tables)]

use wow_ui_sim::lua_api::WowLuaEnv;

const AZEROTH: i32 = 947;
const KALIMDOR: i32 = 1414;
const EASTERN_KINGDOMS: i32 = 1415;
const DUN_MOROGH: i32 = 1426;
const ELWYNN_FOREST: i32 = 1429;
const WESTFALL: i32 = 1436;
const STORMWIND: i32 = 1453;

/// `left, right, top, bottom`, calculated from the two assignment rows.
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
        (KALIMDOR, AZEROTH, [0.0399, 0.4083, 0.0855, 0.887744]),
        (EASTERN_KINGDOMS, AZEROTH, [0.5505, 0.8966, 0.0994, 0.8691]),
        // Two levels: not the zone rect scaled into the cut continent rect.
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

#[test]
fn battleground_has_no_rect_on_azeroth() {
    let env = WowLuaEnv::new().unwrap();
    let results: i32 = env
        .eval("return select('#', C_Map.GetMapRectOnMap(1460, 947))")
        .unwrap();
    assert_eq!(results, 0);
}
