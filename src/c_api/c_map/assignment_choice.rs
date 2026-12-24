//! Choice between the `UiMapAssignment` rows that can stand for an area at a world position.
//!
//! VERIFIED for Forever, Mists and Retail (clean-room answers 142 and 151), the rows of a
//! world map for Mists and Retail (answer 155); INFERRED for the other clients. Each candidate is compared with the current winner. This is not a
//! sort: the order index counts only between rows of one UI map.
use std::cmp::Ordering;

use super::assignments::{Assignment, assignments, map_system};
use super::map_rects::map_link;
use crate::lua_api::SimState;

/// World X (to the north) and Y (to the west) in yards, or a UI position.
pub(super) type Point = (f32, f32);

/// `UIMapType` Cosmic and World are no candidates.
const TYPES_WITHOUT_ASSIGNMENT: std::ops::RangeInclusive<i32> = 0..=1;
/// Maps of a higher `UiMap.System` are no candidates.
const LAST_SYSTEM: i32 = 3;

/// Area depth of a row without an area, and of each row when no area is given.
pub(super) const NO_AREA: u32 = u32::MAX;

pub(super) fn single((x, y): (f64, f64)) -> Point {
    (x as f32, y as f32)
}

pub(super) struct Candidate<'a> {
    pub(super) row: &'a Assignment,
    /// 0 for the area itself, 1 for its parent and so on, or `NO_AREA`.
    pub(super) area_depth: u32,
}

/// Whether the rows of a map take part in the choice for a map system.
pub(super) fn is_candidate_map(sim: &SimState, ui_map: i32, system: i32) -> bool {
    let has_assignment = |map_type| !TYPES_WITHOUT_ASSIGNMENT.contains(&map_type);
    system <= LAST_SYSTEM
        && system == map_system(ui_map)
        && map_link(sim, ui_map).is_some_and(|map| has_assignment(map.map_type))
}

/// The rows that stand for a whole world map: those without an area and without WMO keys.
/// A world map without such a row has one representative.
///
/// Gap: on Wrath all rows count. It reads Retail rows and does not list Kalimdor, so the
/// representative of that world map would be the Uldum of Retail.
pub(super) fn world_map_rows(
    sim: &SimState,
    world_map: i32,
    system: i32,
) -> impl Iterator<Item = Candidate<'static>> {
    let is_eligible = |row: &&Assignment| {
        row.continent >= 0
            && row.continent == world_map
            && is_candidate_map(sim, row.ui_map, system)
    };
    let (keyed, generic): (Vec<_>, Vec<_>) = assignments()
        .iter()
        .filter(is_eligible)
        .partition(|row| !cfg!(feature = "client-wrath") && keys(row).contains(&true));
    let rows = if generic.is_empty() {
        representative(keyed).into_iter().collect()
    } else {
        generic
    };
    rows.into_iter().map(|row| Candidate {
        row,
        area_depth: NO_AREA,
    })
}

/// Which keys a row has, in the order in which their absence counts.
fn keys(row: &Assignment) -> [bool; 3] {
    [row.wmo_group, row.wmo_doodad, row.area].map(|key| key > 0)
}

/// The row with the fewest leading keys, then with the largest world region. The first
/// row wins a tie.
fn representative<'a>(rows: impl IntoIterator<Item = &'a Assignment>) -> Option<&'a Assignment> {
    rows.into_iter().min_by(|a, b| {
        keys(a)
            .cmp(&keys(b))
            .then_with(|| region_area(b).total_cmp(&region_area(a)))
    })
}

fn region_area(row: &Assignment) -> f32 {
    let (min, max) = (single(row.region_min), single(row.region_max));
    (max.0 - min.0) * (max.1 - min.1)
}

/// The winner at the position. The first candidate wins a tie. The region of the winner
/// contains the position if any candidate does; the caller decides about other winners.
pub(super) fn choose<'a>(
    candidates: impl Iterator<Item = Candidate<'a>>,
    world: Point,
) -> Option<&'a Assignment> {
    candidates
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
        let inside = is_inside(self.row, world);
        let winner_inside = is_inside(winner.row, world);
        winner_inside
            .cmp(&inside)
            .then(order_index(self.row, winner.row))
            .then(self.area_depth.cmp(&winner.area_depth))
            .then(has_no_world_map(self.row).cmp(&has_no_world_map(winner.row)))
            .then_with(|| {
                if inside {
                    compare_inside(self.row, winner.row, world)
                } else {
                    let penalty = |row| region_penalty(row, world);
                    penalty(self.row).total_cmp(&penalty(winner.row))
                }
            })
    }
}

fn compare_inside(row: &Assignment, winner: &Assignment, world: Point) -> Ordering {
    let distance = |row| center_distance(row, world);
    scale(row, winner).then_with(|| distance(row).total_cmp(&distance(winner)))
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

pub(super) fn is_inside(row: &Assignment, world: Point) -> bool {
    region_penalty(row, world) < f32::EPSILON
}

/// 0 in the region. No caller has a height, so there is no vertical penalty.
fn region_penalty(row: &Assignment, (x, y): Point) -> f32 {
    let (min, max) = (single(row.region_min), single(row.region_max));
    let dx = outside_penalty(x, min.0, max.0);
    let dy = outside_penalty(y, min.1, max.1);
    dx * dx + dy * dy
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
