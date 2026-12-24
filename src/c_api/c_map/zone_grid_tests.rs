use super::*;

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
