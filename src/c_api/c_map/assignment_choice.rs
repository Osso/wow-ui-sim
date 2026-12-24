//! Choice between the `UiMapAssignment` rows that can stand for an area at a world position.
//!
//! VERIFIED for Forever, Mists and Retail (clean-room answers 142 and 151); INFERRED for
//! Era and Anniversary. Each candidate is compared with the current winner. This is not a
//! sort: the order index counts only between rows of one UI map.
use std::cmp::Ordering;

use super::assignments::Assignment;

/// World X (to the north) and Y (to the west) in yards, or a UI position.
pub(super) type Point = (f32, f32);

/// Area depth of a row without an area.
pub(super) const NO_AREA: u32 = u32::MAX;

pub(super) fn single((x, y): (f64, f64)) -> Point {
    (x as f32, y as f32)
}

pub(super) struct Candidate<'a> {
    pub(super) row: &'a Assignment,
    /// 0 for the area itself, 1 for its parent and so on, or `NO_AREA`.
    pub(super) area_depth: u32,
}

/// The winner at the position. The first candidate wins a tie. A candidate whose region
/// does not contain the position never beats one that does, and the zone position lookup
/// rejects such a winner, so those candidates are left out here.
pub(super) fn choose<'a>(
    candidates: impl Iterator<Item = Candidate<'a>>,
    world: Point,
) -> Option<&'a Assignment> {
    candidates
        .filter(|candidate| is_inside(candidate.row, world))
        .reduce(|winner, candidate| {
            if candidate.compare(&winner, world).is_lt() {
                candidate
            } else {
                winner
            }
        })
        .map(|winner| winner.row)
}

impl Candidate<'_> {
    fn compare(&self, winner: &Self, world: Point) -> Ordering {
        order_index(self.row, winner.row)
            .then(self.area_depth.cmp(&winner.area_depth))
            .then(has_no_world_map(self.row).cmp(&has_no_world_map(winner.row)))
            .then_with(|| scale(self.row, winner.row))
            .then_with(|| {
                let distance = |row| center_distance(row, world);
                distance(self.row).total_cmp(&distance(winner.row))
            })
    }
}

fn order_index(row: &Assignment, winner: &Assignment) -> Ordering {
    if row.ui_map == winner.ui_map {
        row.order_index.cmp(&winner.order_index)
    } else {
        Ordering::Equal
    }
}

fn has_no_world_map(row: &Assignment) -> bool {
    row.continent < 0
}

/// Yards of world X for each unit of UI X. Rows without a UI width have no scale.
fn scale(row: &Assignment, winner: &Assignment) -> Ordering {
    let ui_width = |row: &Assignment| single(row.ui_max).0 - single(row.ui_min).0;
    let world_width =
        |row: &Assignment| (single(row.region_max).0 - single(row.region_min).0).max(0.0);
    if ui_width(row) <= f32::EPSILON || ui_width(winner) <= f32::EPSILON {
        return Ordering::Equal;
    }
    let scale = |row| world_width(row) / ui_width(row);
    scale(row).total_cmp(&scale(winner))
}

/// Squared distance to the center of the world region.
fn center_distance(row: &Assignment, (x, y): Point) -> f32 {
    let (min, max) = (single(row.region_min), single(row.region_max));
    let dx = x - (min.0 + max.0) * 0.5;
    let dy = y - (min.1 + max.1) * 0.5;
    dy * dy + dx * dx
}

fn is_inside(row: &Assignment, (x, y): Point) -> bool {
    let (min, max) = (single(row.region_min), single(row.region_max));
    let dx = outside_penalty(x, min.0, max.0);
    let dy = outside_penalty(y, min.1, max.1);
    dx * dx + dy * dy < f32::EPSILON
}

/// Above the region the native penalty counts from the low edge, not from the high one.
fn outside_penalty(value: f32, low: f32, high: f32) -> f32 {
    if value < low {
        low - value
    } else if value > high {
        value - low
    } else {
        0.0
    }
}

#[cfg(test)]
#[path = "assignment_choice_tests.rs"]
mod tests;
