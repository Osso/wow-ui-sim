use super::assignment_choice::Point;
use super::assignment_choice::single;
use super::assignments::Assignment;
use super::assignments::rows_of;

/// The usable row of a map for a UI position: rows that contain it go first, then the
/// nearest center. The first row wins a tie.
pub fn row_at(ui_map: i32, point: Point) -> Option<&'static Assignment> {
    rows_of(ui_map)
        .filter(|row| has_ui_area(row) && world_map(row).is_some())
        .min_by(|a, b| {
            let is_outside = |row: &Assignment| !contains(row, point);
            let distance = |row: &Assignment| ui_center_distance(row, point);
            is_outside(a)
                .cmp(&is_outside(b))
                .then_with(|| distance(a).total_cmp(&distance(b)))
        })
}

/// The world map and the world position of a position on a UI map.
pub fn on_world_map(ui_map: i32, point: Point) -> Option<(i32, Point)> {
    let row = row_at(ui_map, point)?;
    Some((world_map(row)?, world_position(row, point)))
}

fn has_ui_area(row: &Assignment) -> bool {
    let (min, max) = (single(row.ui_min), single(row.ui_max));
    max.0 - min.0 >= f32::EPSILON && max.1 - min.1 >= f32::EPSILON
}

/// Whether the UI rectangle of the row contains the UI position, edges included.
pub fn contains(row: &Assignment, (x, y): Point) -> bool {
    let (min, max) = (single(row.ui_min), single(row.ui_max));
    (min.0..=max.0).contains(&x) && (min.1..=max.1).contains(&y)
}

fn ui_center_distance(row: &Assignment, (x, y): Point) -> f32 {
    let (min, max) = (single(row.ui_min), single(row.ui_max));
    let dx = (min.0 + max.0) / 2.0 - x;
    let dy = (min.1 + max.1) / 2.0 - y;
    dx * dx + dy * dy
}

/// The world map of a row; a row with a negative `MapID` has the one of its area.
pub fn world_map(row: &Assignment) -> Option<i32> {
    if row.continent >= 0 {
        return Some(row.continent);
    }
    area_world_map(row.area)
}

#[cfg(feature = "retail-12-1-5")]
fn area_world_map(area: i32) -> Option<i32> {
    let area = u32::try_from(area).ok()?;
    sim_data_profile::area_table_retail::get_continent_id(area).map(i32::from)
}

/// The exports of these clients have no row with a negative `MapID`. The Retail rows that
/// Wrath reads have some, for maps that Wrath does not have.
#[cfg(not(feature = "retail-12-1-5"))]
fn area_world_map(_area: i32) -> Option<i32> {
    None
}

/// A position outside the UI rectangle of the row is extrapolated.
pub fn world_position(row: &Assignment, (x, y): Point) -> Point {
    let (ui_min, ui_max) = (single(row.ui_min), single(row.ui_max));
    let (region_min, region_max) = (single(row.region_min), single(row.region_max));
    let tx = (x - ui_min.0) / (ui_max.0 - ui_min.0);
    let ty = (y - ui_min.1) / (ui_max.1 - ui_min.1);
    (
        blend(region_max.0, region_min.0, ty),
        blend(region_max.1, region_min.1, tx),
    )
}

pub fn blend(start: f32, end: f32, fraction: f32) -> f32 {
    (1.0 - fraction) * start + fraction * end
}
