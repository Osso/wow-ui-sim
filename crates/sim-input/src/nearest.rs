//! Retail 70688 spatial nearest-target selection (R88h229).

use std::collections::HashMap;

use crate::{NearestTargetUnit, NearestTargetWorld, TargetInfo};

const CONE_NEAR_EDGE: f32 = 30_f32.to_radians();
const CONE_FAR_EDGE: f32 = 330_f32.to_radians();
const IN_CONE_DISTANCE_SQUARED: f32 = 2601.0;
const OUTSIDE_CONE_DISTANCE_SQUARED: f32 = 100.0;
const SKIP_NEAREST_CREATURE_TYPE: u32 = 1;
const MEASURED_SMALL_LIST_LIMIT: usize = 8;
const LIST_REUSE_MS: u32 = 3_000;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NearestCategory {
    /// `TargetNearest`: no relationship test.
    Any,
    Enemy,
    EnemyPlayer,
    Friend,
    FriendPlayer,
}

/// Prepared candidate order, reused by later selections in the same category.
pub struct NearestTargetList {
    category: NearestCategory,
    built_at: u32,
    order: Vec<String>,
    cursor: usize,
}

/// Host facts for one spatial selection.
pub struct SpatialSelection<'a> {
    pub category: NearestCategory,
    pub reverse: bool,
    pub now_ms: u32,
    pub world: &'a NearestTargetWorld,
    pub current: Option<&'a TargetInfo>,
    /// Only a new list needs facing; reuse of a recent list does not.
    pub facing: Option<f32>,
}

impl SpatialSelection<'_> {
    pub fn select(&self, cached: &mut Option<NearestTargetList>) -> Option<TargetInfo> {
        if let Some(list) = cached
            .as_mut()
            .filter(|list| list.is_recent(self.category, self.now_ms))
            && let Some(start) = list.reuse_start(self.current, self.reverse)
        {
            return list.scan_from(self.world, start);
        }
        let order = rank_candidates(self.world, self.facing?);
        let start = fresh_start(&order, self.current);
        let list = cached.insert(NearestTargetList {
            category: self.category,
            built_at: self.now_ms,
            order,
            cursor: start,
        });
        list.scan_from(self.world, start)
    }
}

impl NearestTargetList {
    fn is_recent(&self, category: NearestCategory, now: u32) -> bool {
        !self.order.is_empty()
            && self.category == category
            && now.wrapping_sub(self.built_at) < LIST_REUSE_MS
    }

    fn reuse_start(&self, current: Option<&TargetInfo>, reverse: bool) -> Option<usize> {
        if current.is_none_or(|unit| Some(&unit.guid) != self.order.get(self.cursor)) {
            return Some(self.cursor);
        }
        if reverse {
            return Some(self.cursor.checked_sub(1).unwrap_or(self.order.len() - 1));
        }
        // A forward step past the last entry asks for a freshly prepared list.
        let next = self.cursor + 1;
        (next < self.order.len()).then_some(next)
    }

    fn scan_from(&mut self, world: &NearestTargetWorld, start: usize) -> Option<TargetInfo> {
        self.cursor = start;
        let (index, unit) = scan_forward(world, &self.order, start, self.category)?;
        self.cursor = index;
        Some(unit.clone())
    }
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
    use NearestCategory::{Any, Enemy, EnemyPlayer, Friend, FriendPlayer};
    if matches!(category, EnemyPlayer | FriendPlayer) && !row.unit.is_player {
        return false;
    }
    if row.unit.health <= 0 {
        return false;
    }
    match category {
        Any => true,
        Enemy | EnemyPlayer => row.can_attack && !row.is_ghost && !row.feigning_death,
        Friend | FriendPlayer => row.can_assist,
    }
}

/// A direction for a target choice, all angles in radians.
pub struct DirectionQuery {
    pub category: NearestCategory,
    /// A world direction, clockwise.
    pub direction: f32,
    /// The full angle; at least and by default one eighth of pi.
    pub cone: Option<f32>,
    /// Facing of the player; units behind it are no candidates.
    pub facing: Option<f32>,
}

/// VERIFIED (answer 647, A): a unit in the cone comes before one outside. Inside, the least distance wins; outside,
/// the least `distance * (1 - cos)^2`. INFERRED: the distance inside is that of the world, not of the screen, and
/// the test of the forward side is the half space before the player.
pub fn nearest_in_direction<'a>(
    world: &'a NearestTargetWorld,
    query: &DirectionQuery,
) -> Option<&'a TargetInfo> {
    const LEAST_CONE: f32 = std::f32::consts::FRAC_PI_8;
    let least_cosine = (query.cone.unwrap_or(LEAST_CONE).max(LEAST_CONE) / 2.0).cos();
    let direction = [query.direction.cos(), -query.direction.sin()];
    let rank = |row: &NearestTargetUnit| {
        let [x, y, z] = std::array::from_fn(|axis| row.position[axis] - world.origin[axis]);
        let squared = x * x + y * y + z * z;
        let is_before = query
            .facing
            .is_none_or(|facing| x * facing.cos() + y * facing.sin() > 0.0);
        if squared > IN_CONE_DISTANCE_SQUARED || !is_before {
            return None;
        }
        let cosine = (x * direction[0] + y * direction[1]) / x.hypot(y).max(f32::EPSILON);
        let is_outside = cosine < least_cosine;
        let score = if is_outside {
            squared.sqrt() * (1.0 - cosine).powi(2)
        } else {
            squared
        };
        Some((is_outside, score))
    };
    world
        .candidates
        .iter()
        .filter(|row| eligible(row, query.category))
        .filter(|row| row.creature_type_flags & SKIP_NEAREST_CREATURE_TYPE == 0)
        .filter_map(|row| Some((rank(row)?, row)))
        .min_by(|(left, _), (right, _)| left.0.cmp(&right.0).then(left.1.total_cmp(&right.1)))
        .map(|(_, row)| &row.unit)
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

#[cfg(test)]
mod tests;
