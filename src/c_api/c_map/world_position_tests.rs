use super::*;

fn row() -> Assignment {
    Assignment {
        ui_map: 1,
        order_index: 0,
        continent: 0,
        area: 0,
        wmo_group: 0,
        wmo_doodad: 0,
        ui_min: (0.0, 0.0),
        ui_max: (0.5, 1.0),
        region_min: (100.0, 200.0),
        region_max: (200.0, 400.0),
    }
}

#[test]
fn map_position_uses_the_ui_rectangle_of_the_row() {
    // North is up and west is left.
    assert_eq!(map_position(&row(), (200.0, 400.0)), (0.0, 0.0));
    assert_eq!(map_position(&row(), (100.0, 200.0)), (0.5, 1.0));
    assert_eq!(map_position(&row(), (125.0, 400.0)), (0.0, 0.75));
}

#[test]
fn position_outside_the_region_is_extrapolated() {
    assert_eq!(map_position(&row(), (0.0, 0.0)), (1.0, 2.0));
}

#[test]
fn region_without_a_span_gives_the_middle() {
    let mut flat = row();
    flat.region_max.0 = flat.region_min.0;
    assert_eq!(map_position(&flat, (100.0, 400.0)), (0.0, 0.5));
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn negative_world_map_comes_from_the_area() {
    let mut unspecified = row();
    unspecified.continent = -1;
    assert_eq!(world_map(&unspecified), None);
    unspecified.area = 14620;
    assert_eq!(world_map(&unspecified), Some(2444));
}
