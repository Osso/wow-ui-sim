//! Retail 70688 spatial nearest-target selection (R88h229).

use std::collections::HashMap;

use super::{NearestCategory, TargetInfo};
use crate::lua_api::game_data::{NearestTargetUnit, NearestTargetWorld};

const CONE_NEAR_EDGE: f32 = 30_f32.to_radians();
const CONE_FAR_EDGE: f32 = 330_f32.to_radians();
const IN_CONE_DISTANCE_SQUARED: f32 = 2601.0;
const OUTSIDE_CONE_DISTANCE_SQUARED: f32 = 100.0;
const SKIP_NEAREST_CREATURE_TYPE: u32 = 1;
const MEASURED_SMALL_LIST_LIMIT: usize = 8;

pub(super) fn select(
    world: &NearestTargetWorld,
    facing: Option<f64>,
    category: NearestCategory,
    current: Option<&TargetInfo>,
) -> Option<TargetInfo> {
    let order = rank_candidates(world, facing? as f32);
    let start = fresh_start(&order, current);
    scan_forward(world, &order, start, category).map(|(_, unit)| unit.clone())
}

fn fresh_start(order: &[String], current: Option<&TargetInfo>) -> usize {
    let first_is_current = current.is_some_and(|unit| order.first() == Some(&unit.guid));
    usize::from(order.len() > 1 && first_is_current)
}

fn scan_forward<'a>(
    world: &'a NearestTargetWorld,
    order: &[String],
    start: usize,
    category: NearestCategory,
) -> Option<(usize, &'a TargetInfo)> {
    let resolved: HashMap<_, _> = world
        .candidates
        .iter()
        .map(|row| (row.unit.guid.as_str(), row))
        .collect();
    let positions = (start..order.len()).chain(0..start);
    for index in positions {
        if let Some(row) = resolved
            .get(order[index].as_str())
            .filter(|row| eligible(row, category))
        {
            return Some((index, &row.unit));
        }
    }
    None
}

fn eligible(row: &NearestTargetUnit, category: NearestCategory) -> bool {
    use NearestCategory::{Enemy, EnemyPlayer, Friend, FriendPlayer};
    if matches!(category, EnemyPlayer | FriendPlayer) && !row.unit.is_player {
        return false;
    }
    if row.unit.health <= 0 {
        return false;
    }
    match category {
        Enemy | EnemyPlayer => row.can_attack && !row.feigning_death,
        Friend | FriendPlayer => row.can_assist,
    }
}

struct RankedCandidate<'a> {
    guid: &'a str,
    priority: bool,
    distance_squared: f32,
}

fn rank_candidates(world: &NearestTargetWorld, facing: f32) -> Vec<String> {
    let mut ranked: Vec<_> = world
        .candidates
        .iter()
        .filter_map(|row| score_candidate(row, world.origin, facing))
        .collect();
    if ranked.len() <= MEASURED_SMALL_LIST_LIMIT {
        sort_small_list(&mut ranked);
    } else {
        // UNKNOWN: native ties on lists larger than the measured small-list sort.
        ranked.sort_unstable_by(compare_candidates);
    }
    ranked.into_iter().map(|row| row.guid.to_owned()).collect()
}

fn score_candidate(
    row: &NearestTargetUnit,
    origin: [f32; 3],
    facing: f32,
) -> Option<RankedCandidate<'_>> {
    if row.creature_type_flags & SKIP_NEAREST_CREATURE_TYPE != 0 {
        return None;
    }
    let [x, y, z] = std::array::from_fn(|index| row.position[index] - origin[index]);
    let distance_squared = x * x + y * y + z * z;
    let angle = (y.atan2(x) - facing).rem_euclid(std::f32::consts::TAU);
    let priority = angle < CONE_NEAR_EDGE || angle > CONE_FAR_EDGE;
    let cap = if priority {
        IN_CONE_DISTANCE_SQUARED
    } else {
        OUTSIDE_CONE_DISTANCE_SQUARED
    };
    (angle.is_finite() && distance_squared <= cap).then_some(RankedCandidate {
        guid: &row.unit.guid,
        priority,
        distance_squared,
    })
}

fn compare_candidates(
    left: &RankedCandidate<'_>,
    right: &RankedCandidate<'_>,
) -> std::cmp::Ordering {
    right
        .priority
        .cmp(&left.priority)
        .then_with(|| left.distance_squared.total_cmp(&right.distance_squared))
}

fn sort_small_list(rows: &mut [RankedCandidate<'_>]) {
    for last in (1..rows.len()).rev() {
        // max_by keeps the last equal item; visit backward to keep the first.
        let greatest = (0..=last)
            .rev()
            .max_by(|&left, &right| compare_candidates(&rows[left], &rows[right]))
            .expect("nonempty selection range");
        rows.swap(greatest, last);
    }
}
