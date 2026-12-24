//! `C_Map.GetMapPosFromWorldPos` and `C_Map.GetWorldPosFromMapPos` on the maps of each
//! client. The expected values come from the `UiMapAssignment` rows.
use wow_ui_sim::lua_api::WowLuaEnv;

/// Classic world maps have their own IDs on Forever, Era and Anniversary.
const DUROTAR: i32 = if cfg!(client_map_tables) { 1411 } else { 1 };
const KALIMDOR: i32 = if cfg!(client_map_tables) { 1414 } else { 12 };
const EASTERN_KINGDOMS: i32 = if cfg!(client_map_tables) { 1415 } else { 13 };
const READS_RETAIL_ROWS: bool = cfg!(feature = "retail-12-1-5") || cfg!(feature = "client-wrath");

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        r#"
        DUROTAR, KALIMDOR, EASTERN_KINGDOMS = {DUROTAR}, {KALIMDOR}, {EASTERN_KINGDOMS}
        -- Durotar at (0.25, 0.75).
        DUROTAR_POINT = {{ x = -835.417, y = -3284.375 }}
        SOUTH_OF_THE_CONTINENT = {{ x = -20000, y = 3000 }}
        function count(...) return select('#', ...) end
        "#
    ))
    .unwrap();
    env
}

fn map_position(env: &WowLuaEnv, arguments: &str) -> (i32, f64, f64) {
    env.eval(&format!(
        "local id, point = C_Map.GetMapPosFromWorldPos({arguments}); return id, point:GetXY()"
    ))
    .unwrap()
}

fn result_count(env: &WowLuaEnv, call: &str) -> i32 {
    env.eval(&format!("return count(C_Map.{call})")).unwrap()
}

#[track_caller]
fn assert_position((x, y): (f64, f64), expected: (f64, f64), tolerance: f64) {
    let near = |a: f64, b: f64| (a - b).abs() < tolerance;
    assert!(
        near(x, expected.0) && near(y, expected.1),
        "({x}, {y}) is not {expected:?}"
    );
}

/// The row of a zone has an area, so it does not stand for the world map.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn world_position_in_a_zone_gives_the_continent() {
    let y_on_kalimdor = if READS_RETAIL_ROWS { 0.53579 } else { 0.55579 };
    let (id, x, y) = map_position(&env(), "1, DUROTAR_POINT");
    assert_eq!(id, KALIMDOR);
    assert_position((x, y), (0.55302, y_on_kalimdor), 0.0001);
}

/// Gap: all rows count on Wrath, which reads Retail rows and does not list Kalimdor.
#[cfg(feature = "client-wrath")]
#[test]
fn world_position_in_a_zone_gives_the_zone() {
    let (id, x, y) = map_position(&env(), "1, DUROTAR_POINT");
    assert_eq!(id, DUROTAR);
    assert_position((x, y), (0.25, 0.75), 0.0001);
}

/// The rows of Burning Blade Coven (2) contain the point and have no area, but have WMO keys.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn row_with_a_wmo_key_does_not_stand_for_the_world_map() {
    let (id, x, y) = map_position(&env(), "1, {x=-83, y=-4300}");
    assert_eq!(id, KALIMDOR);
    assert_position((x, y), (0.58062, 0.50512), 0.0001);
}

/// All rows of the battleground have an area, so the largest one stands for the world map.
#[test]
fn world_map_without_a_generic_row_has_a_representative() {
    let alterac_valley = if cfg!(client_map_tables) { 1459 } else { 91 };
    let (id, x, y) = map_position(&env(), "30, {x=500, y=-500}");
    assert_eq!(id, alterac_valley);
    assert_position((x, y), (0.53835, 0.20723), 0.0001);
}

#[test]
fn map_position_gives_the_world_map_and_the_world_position() {
    let (id, x, y): (i32, f64, f64) = env()
        .eval(
            r#"
            local id, point = C_Map.GetWorldPosFromMapPos(DUROTAR, {x=0.25, y=0.75})
            return id, point:GetXY()
            "#,
        )
        .unwrap();
    assert_eq!(id, 1);
    assert_position((x, y), (-835.417, -3284.375), 0.01);
}

#[test]
fn map_position_survives_the_round_trip() {
    env()
        .exec(
            r#"
            for _, start in ipairs({{x=0.25, y=0.75}, {x=0.4, y=0.3}, {x=0.6, y=0.5}}) do
                local continent, world = C_Map.GetWorldPosFromMapPos(DUROTAR, start)
                local id, point = C_Map.GetMapPosFromWorldPos(continent, world, DUROTAR)
                assert(id == DUROTAR, id)
                assert(math.abs(point.x - start.x) < 0.0001, point.x)
                assert(math.abs(point.y - start.y) < 0.0001, point.y)
            end
            "#,
        )
        .unwrap();
}

/// No region contains the point south of the continent, so the winner is extrapolated.
#[test]
fn world_position_outside_all_regions_is_extrapolated() {
    let expected = if cfg!(client_map_tables) {
        (0.36932, 1.17046)
    } else if READS_RETAIL_ROWS {
        (0.3832, 1.16694)
    } else {
        (0.3724, 1.14831)
    };
    let (id, x, y) = map_position(&env(), "0, SOUTH_OF_THE_CONTINENT");
    assert_eq!(id, EASTERN_KINGDOMS);
    assert_position((x, y), expected, 0.0001);
}

#[test]
fn map_position_outside_the_map_is_extrapolated() {
    let (x, y): (f64, f64) = env()
        .eval(
            r#"
            local _, inside = C_Map.GetWorldPosFromMapPos(DUROTAR, {x=0.5, y=0.5})
            local _, edge = C_Map.GetWorldPosFromMapPos(DUROTAR, {x=1, y=0.5})
            local _, outside = C_Map.GetWorldPosFromMapPos(DUROTAR, {x=1.5, y=0.5})
            return outside.x - edge.x, (outside.y - edge.y) - (edge.y - inside.y)
            "#,
        )
        .unwrap();
    assert_position((x, y), (0.0, 0.0), 0.01);
}

/// The winner is Kalimdor, on Wrath Durotar itself.
#[test]
fn override_zone_gets_the_converted_position() {
    let (id, x, y) = map_position(&env(), "1, DUROTAR_POINT, DUROTAR");
    assert_eq!(id, DUROTAR);
    assert_position((x, y), (0.25, 0.75), 0.0001);
}

/// The winner and the override are different maps of one continent.
#[cfg(any(feature = "client-mists", feature = "retail-12-1-5"))]
#[test]
fn override_beside_the_winner_converts_through_the_continent() {
    let (arguments, override_map, expected) = if cfg!(feature = "client-mists") {
        // Dalaran to Borean Tundra.
        ("571, {x=5790, y=637.5}, 114", 114, (1.37622, -0.23209))
    } else {
        // Quel'Thalas to Arathi Highlands.
        ("0, {x=7334.39, y=-8158.333}, 14", 14, (2.02217, -3.22417))
    };
    let (id, x, y) = map_position(&env(), arguments);
    assert_eq!(id, override_map);
    assert_position((x, y), expected, 0.001);
}

/// Azuremyst Isle has a rectangle on Kalimdor, but its rows are on another world map.
#[cfg(any(feature = "client-mists", feature = "retail-12-1-5"))]
#[test]
fn override_without_a_row_of_the_world_map_returns_no_values() {
    let call = "GetMapPosFromWorldPos(1, DUROTAR_POINT, 97)";
    assert_eq!(result_count(&env(), call), 0);
}

#[test]
fn override_map_equal_to_the_winner_changes_nothing() {
    let env = env();
    let plain = map_position(&env, "0, SOUTH_OF_THE_CONTINENT");
    let with_override = map_position(&env, "0, SOUTH_OF_THE_CONTINENT, EASTERN_KINGDOMS");
    assert_eq!(plain.0, EASTERN_KINGDOMS);
    assert_eq!(with_override, plain);
}

#[test]
fn zero_override_is_no_override() {
    let env = env();
    let plain = map_position(&env, "0, SOUTH_OF_THE_CONTINENT");
    assert_eq!(map_position(&env, "0, SOUTH_OF_THE_CONTINENT, 0"), plain);
}

#[test]
fn conversion_without_a_result_returns_no_values() {
    let env = env();
    for call in [
        // No assignment of this world map.
        "GetMapPosFromWorldPos(999999, DUROTAR_POINT)",
        // The override is on another continent, or is not a map.
        "GetMapPosFromWorldPos(1, DUROTAR_POINT, EASTERN_KINGDOMS)",
        "GetMapPosFromWorldPos(1, DUROTAR_POINT, 999999)",
        "GetWorldPosFromMapPos(999999, {x=0.5, y=0.5})",
    ] {
        assert_eq!(result_count(&env, call), 0, "{call}");
    }
}

#[test]
fn coordinates_must_be_numbers() {
    env()
        .exec(
            r#"
            assert(not pcall(C_Map.GetMapPosFromWorldPos, 1, {x='bad', y=400}))
            assert(not pcall(C_Map.GetMapPosFromWorldPos, 1))
            assert(not pcall(C_Map.GetWorldPosFromMapPos, DUROTAR, {x=0.5}))
            assert(not pcall(C_Map.GetWorldPosFromMapPos, DUROTAR))
            "#,
        )
        .unwrap();
}
