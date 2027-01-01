use super::*;

const WORLD: Point = (50.0, 50.0);

/// A row of `ui_map` with the whole UI and a square world region.
fn row(ui_map: i32, low: f64, high: f64) -> Assignment {
    Assignment {
        ui_map,
        order_index: 0,
        continent: 0,
        area: 0,
        wmo_group: 0,
        wmo_doodad: 0,
        ui_min: (0.0, 0.0),
        ui_max: (1.0, 1.0),
        region_min: (low, low),
        region_max: (high, high),
    }
}

fn winner(rows: &[(&Assignment, u32)]) -> Option<i32> {
    let candidates = rows
        .iter()
        .map(|&(row, area_depth)| Candidate { row, area_depth });
    choose(candidates, WORLD).map(|row| row.ui_map)
}

#[test]
fn row_that_contains_the_position_wins_against_a_nearer_area() {
    let (zone, continent) = (row(1, 60.0, 70.0), row(2, 0.0, 100.0));
    assert_eq!(winner(&[(&zone, 0), (&continent, NO_AREA)]), Some(2));
    assert_eq!(winner(&[(&zone, 0)]), Some(1));
}

/// Above a region the penalty counts from its low edge.
#[test]
fn smaller_penalty_wins_when_no_row_contains_the_position() {
    let (one_yard_below, ten_yards_above) = (row(1, 0.0, 49.0), row(2, 60.0, 70.0));
    let rows = [(&one_yard_below, NO_AREA), (&ten_yards_above, NO_AREA)];
    assert_eq!(winner(&rows), Some(2));
}

#[test]
fn nearer_area_wins_against_a_smaller_scale() {
    let (area, parent) = (row(1, 0.0, 100.0), row(2, 40.0, 60.0));
    assert_eq!(winner(&[(&parent, 1), (&area, 0)]), Some(1));
}

#[test]
fn smaller_scale_wins_against_a_nearer_center() {
    let (small, large) = (row(1, 45.0, 65.0), row(2, 0.0, 100.0));
    assert_eq!(winner(&[(&large, 0), (&small, 0)]), Some(1));
}

#[test]
fn scale_is_the_world_width_for_the_ui_width() {
    let mut part = row(1, 40.0, 60.0);
    part.ui_max.0 = 0.1;
    let whole = row(2, 0.0, 100.0);
    assert_eq!(winner(&[(&part, 0), (&whole, 0)]), Some(2));
}

#[test]
fn nearer_center_wins_at_an_equal_scale() {
    let (far, near) = (row(1, 45.0, 65.0), row(2, 41.0, 61.0));
    assert_eq!(winner(&[(&far, 0), (&near, 0)]), Some(2));
}

#[test]
fn first_row_wins_a_tie() {
    let (first, second) = (row(9, 0.0, 100.0), row(2, 0.0, 100.0));
    assert_eq!(winner(&[(&first, 0), (&second, 0)]), Some(9));
}

#[test]
fn order_index_counts_only_inside_one_map() {
    let world = (50.0, 50.0);
    let mut late = row(1, 40.0, 60.0);
    late.order_index = 1;
    let (early, other) = (row(1, 0.0, 100.0), row(2, 0.0, 100.0));
    let candidate = |row| Candidate { row, area_depth: 0 };
    let chosen = choose([&late, &early].map(candidate).into_iter(), world);
    assert_eq!(chosen.map(|row| row.region_min), Some((0.0, 0.0)));
    assert_eq!(winner(&[(&late, 0), (&other, 0)]), Some(1));
}

fn represented_by(rows: &[Assignment]) -> Option<i32> {
    representative(rows).map(|row| row.ui_map)
}

#[test]
fn row_with_the_largest_region_represents_a_world_map() {
    let rows = [row(1, 0.0, 10.0), row(2, 0.0, 30.0), row(3, 40.0, 70.0)];
    assert_eq!(represented_by(&rows), Some(2));
    assert_eq!(represented_by(&[]), None);
}

/// The absence of a group key counts before that of a doodad key, and that before an area.
#[test]
fn keys_count_before_the_region_of_a_representative() {
    let (mut group, mut doodad, mut area) =
        (row(1, 0.0, 90.0), row(2, 0.0, 50.0), row(3, 0.0, 9.0));
    group.wmo_group = 5;
    doodad.wmo_doodad = 5;
    area.area = 5;
    let rows = [group, doodad, area];
    assert_eq!(represented_by(&rows), Some(3));
    assert_eq!(represented_by(&rows[..2]), Some(2));
}
