use super::*;
use crate::c_api::c_map::assignment_choice::NO_AREA;

const EASTERN_KINGDOMS: i32 = 0;
const ELWYNN: i32 = 12;
const ELWYNN_MAP: i32 = if cfg!(client_map_tables) { 1429 } else { 37 };
const GOLDSHIRE: i32 = 87;

fn runs(world_map: i32) -> &'static [Run] {
    &ZoneTables::get().grid(world_map).unwrap().runs
}

#[test]
fn ui_corners_are_the_corners_of_the_world_region() {
    let row = row_at(ELWYNN_MAP, (0.0, 0.0)).unwrap();
    let (min, max) = (single(row.region_min), single(row.region_max));
    assert_eq!(world_position(row, (0.0, 0.0)), max);
    assert_eq!(world_position(row, (1.0, 1.0)), min);
    assert_eq!(world_position(row, (1.0, 0.0)), (max.0, min.1));
}

#[test]
fn world_position_is_truncated_to_its_cell() {
    assert_eq!(world_cell((0.0, 0.0)), Some(64 * 128 + 64));
    // North and west have the lower rows and columns; one cell is 266.67 yards.
    assert_eq!(world_cell((266.0, 0.0)), Some(63 * 128 + 64));
    assert_eq!(world_cell((-266.0, 0.0)), Some(64 * 128 + 64));
    assert_eq!(world_cell((-267.0, 267.0)), Some(65 * 128 + 62));
}

#[test]
fn position_outside_the_world_map_has_no_cell() {
    assert_eq!(world_cell((17_066.0, 17_066.0)), Some(0));
    assert_eq!(world_cell((-17_066.0, -17_066.0)), Some(127 * 128 + 127));
    assert_eq!(world_cell((17_067.0, 0.0)), None);
    assert_eq!(world_cell((0.0, -17_067.0)), None);
}

#[test]
fn cell_has_the_area_of_its_run() {
    let runs = [(0, 0), (10, 7), (12, 0)].map(|(first_cell, area)| Run { first_cell, area });
    let areas = [0, 9, 10, 11, 12, 16_383].map(|cell| cell_area(&runs, cell));
    assert_eq!(areas, [0, 0, 7, 7, 0, 0]);
}

#[test]
fn goldshire_is_an_area_of_elwynn() {
    let cell = world_cell((-9_467.0, -133.0)).unwrap();
    assert_eq!(cell_area(runs(EASTERN_KINGDOMS), cell), GOLDSHIRE);
    let ancestry: Vec<i32> = ZoneTables::get().ancestry(GOLDSHIRE).collect();
    assert_eq!(ancestry, [GOLDSHIRE, ELWYNN]);
}

#[test]
fn battlegrounds_have_no_grid() {
    assert!(ZoneTables::get().grid(489).is_none());
}

const WORLD: Point = (50.0, 50.0);

/// A row for the whole UI map, with a square world region.
fn region(ui_map: i32, area: i32, min: f64, max: f64) -> Assignment {
    Assignment {
        ui_map,
        order_index: 0,
        continent: EASTERN_KINGDOMS,
        area,
        wmo_group: 0,
        wmo_doodad: 0,
        ui_min: (0.0, 0.0),
        ui_max: (1.0, 1.0),
        region_min: (min, min),
        region_max: (max, max),
    }
}

/// The candidate of a row for a position in Goldshire, as `rows_where` builds it.
fn candidate(row: &Assignment) -> Option<Candidate<'_>> {
    let area_depth = match row.area {
        0 => NO_AREA,
        assigned => {
            (0..)
                .zip([GOLDSHIRE, ELWYNN])
                .find(|&(_, id)| id == assigned)?
                .0
        }
    };
    Some(Candidate { row, area_depth })
}

/// The choice of `assigned_map`, which rejects a winner outside its region.
fn winning_map(rows: &[Assignment]) -> Option<i32> {
    choose(rows.iter().filter_map(candidate), WORLD)
        .filter(|row| is_inside(row, WORLD))
        .map(|row| row.ui_map)
}

#[test]
fn containing_continent_goes_before_the_zone_of_a_coast_area() {
    let (zone, continent) = (region(1, GOLDSHIRE, 60.0, 90.0), region(2, 0, 0.0, 100.0));
    assert_eq!(winning_map(&[zone, continent]), Some(2));
}

#[test]
fn position_outside_each_region_gives_no_map() {
    let rows = [region(1, GOLDSHIRE, 60.0, 90.0), region(2, 0, 51.0, 100.0)];
    assert_eq!(winning_map(&rows), None);
}

#[test]
fn nearer_area_wins_and_a_row_without_an_area_is_last() {
    let rows = [
        region(1, 0, 40.0, 60.0),
        region(2, ELWYNN, 0.0, 100.0),
        region(3, GOLDSHIRE, 0.0, 100.0),
        region(4, 40, 40.0, 60.0),
    ];
    assert_eq!(winning_map(&rows), Some(3));
    assert_eq!(winning_map(&rows[..2]), Some(2));
    assert_eq!(winning_map(&rows[3..]), None, "not a parent area");
}

#[test]
fn order_index_decides_only_between_rows_of_one_map() {
    let later = |row| Assignment {
        order_index: 1,
        ..row
    };
    let far_area = || region(1, ELWYNN, 0.0, 100.0);
    let near_area = |ui_map| later(region(ui_map, GOLDSHIRE, 0.0, 100.0));
    assert_eq!(winning_map(&[near_area(2), far_area()]), Some(2));

    let rows = [near_area(1), far_area()];
    let winner = choose(rows.iter().filter_map(candidate), WORLD);
    assert_eq!(winner.unwrap().area, ELWYNN);
}

#[test]
fn scale_then_center_distance_then_table_order_break_a_tie() {
    let zone = |ui_map, min, max| region(ui_map, ELWYNN, min, max);
    assert_eq!(
        winning_map(&[zone(1, 0.0, 100.0), zone(2, 45.0, 85.0)]),
        Some(2),
        "smaller scale, farther center"
    );
    assert_eq!(
        winning_map(&[zone(1, 0.0, 60.0), zone(2, 25.0, 85.0)]),
        Some(2),
        "nearer center"
    );
    assert_eq!(
        winning_map(&[zone(1, 0.0, 60.0), zone(2, 0.0, 60.0)]),
        Some(1),
        "first row"
    );
    let no_width = Assignment {
        ui_max: (0.0, 1.0),
        ..zone(1, 0.0, 100.0)
    };
    assert_eq!(
        winning_map(&[no_width, zone(2, 45.0, 85.0)]),
        Some(1),
        "no scale: nearer center"
    );
}

/// `UiMapAssignment` row 45033 of Mists, Retail and PTR: map 160 on continent 600, with a UI
/// rectangle from (-32.76, -48.83) to (31.77, 47.95) for the region of +-20000 yards.
fn is_row_45033(row: &Assignment) -> bool {
    (row.ui_map, row.continent, row.region_max.0) == (160, 600, 20000.0) && row.ui_min.0 < -32.0
}

/// So the UI position of a containing row is on its map, with one row as the exception.
#[test]
fn ui_rectangles_are_inside_their_map() {
    assert!(assignments().iter().filter(|row| is_row_45033(row)).count() <= 1);
    for row in assignments().iter().filter(|row| !is_row_45033(row)) {
        assert!(row.ui_min.0 >= 0.0 && row.ui_min.1 >= 0.0, "{}", row.ui_map);
        assert!(row.ui_max.0 <= 1.0 && row.ui_max.1 <= 1.0, "{}", row.ui_map);
    }
}
