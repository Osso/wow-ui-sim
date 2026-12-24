use super::*;

/// Classic world maps have their own IDs on Forever, Era and Anniversary.
const DUROTAR: i32 = if cfg!(client_map_tables) { 1411 } else { 1 };
const MULGORE: i32 = if cfg!(client_map_tables) { 1412 } else { 7 };
const KALIMDOR: i32 = if cfg!(client_map_tables) { 1414 } else { 12 };
const EASTERN_KINGDOMS: i32 = if cfg!(client_map_tables) { 1415 } else { 13 };
const START: Point = (0.25, 0.75);

fn convert(from: i32, to: i32, point: Point) -> Option<Point> {
    position_on_map(&SimState::default(), from, to, point)
}

#[track_caller]
fn assert_near(actual: Option<Point>, expected: Point) {
    let (x, y) = actual.expect("the maps have a conversion");
    let is_near = (x - expected.0).abs() < 0.001 && (y - expected.1).abs() < 0.001;
    assert!(is_near, "({x}, {y}) is not {expected:?}");
}

#[test]
fn same_map_keeps_the_position() {
    assert_eq!(convert(DUROTAR, DUROTAR, START), Some(START));
}

#[test]
fn parent_and_child_conversions_are_inverse() {
    let on_parent = convert(DUROTAR, KALIMDOR, START).unwrap();
    assert_near(convert(KALIMDOR, DUROTAR, on_parent), START);
}

#[test]
fn sibling_zones_convert_through_their_continent() {
    let expected = if cfg!(feature = "client-wowforever") {
        (0.93653, 0.26866)
    } else if cfg!(client_map_tables) {
        (1.03792, 0.16423)
    } else {
        (1.00707, 0.18349)
    };
    let on_mulgore = convert(DUROTAR, MULGORE, START);
    assert_near(on_mulgore, expected);
    assert_near(convert(MULGORE, DUROTAR, on_mulgore.unwrap()), START);
}

/// Cape of Stranglethorn is in Stranglethorn Vale, Shimmering Expanse in Vashj'ir; both
/// parents are in the Eastern Kingdoms.
#[cfg(not(client_map_tables))]
#[test]
fn zones_of_different_parents_convert_through_their_continent() {
    let (cape, expanse) = (210, 205);
    let on_expanse = convert(cape, expanse, START);
    assert_near(on_expanse, (1.14626, 3.01047));
    assert_near(convert(expanse, cape, on_expanse.unwrap()), START);
}

/// Both continents have a rectangle on Azeroth, but its type ends the way up.
#[test]
fn continents_have_no_conversion_through_azeroth() {
    assert!(convert(KALIMDOR, 947, START).is_some());
    assert_eq!(convert(DUROTAR, EASTERN_KINGDOMS, START), None);
}

#[test]
fn unknown_map_has_no_conversion() {
    assert_eq!(convert(DUROTAR, 999_999, START), None);
    assert_eq!(convert(999_999, DUROTAR, START), None);
}

/// Khaz Algar has flag bit 21.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn zone_of_khaz_algar_has_the_position_of_khaz_algar_on_azeroth() {
    let (isle_of_dorn, khaz_algar, azeroth) = (2248, 2274, 947);
    let on_azeroth = convert(isle_of_dorn, azeroth, START);
    assert_near(on_azeroth, (0.264, 0.858));
    assert_eq!(on_azeroth, convert(khaz_algar, azeroth, START));
    assert_ne!(convert(isle_of_dorn, khaz_algar, START), Some(START));
}
