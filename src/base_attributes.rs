//! The attributes of the player without items. See `docs/specs/base-attributes.md`.
use crate::client_profile::{ACTIVE, ClientProfile};

/// Strength, Agility, Stamina, Intellect, Spirit.
pub(crate) type Attributes = [f64; 5];

#[derive(Debug, Clone, Copy)]
pub(crate) struct Character {
    /// Index into `RACE_DATA`.
    pub race_index: usize,
    pub class_index: i32,
    pub level: i32,
}

/// Retail, PTR and Mists have fixed scenario values.
const SCENARIO: Attributes = [120.0, 100.0, 350.0, 100.0, 0.0];

pub(crate) fn base_attributes(character: Character) -> Attributes {
    let is_modern = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists
    );
    let Some(points) = class_points(character.class_index).filter(|_| !is_modern) else {
        return SCENARIO;
    };
    let race = race_offset(character.race_index);
    std::array::from_fn(|index| {
        let of_class = value_at(points, character.level, index);
        of_class.round() + race[index]
    })
}

/// The curve through the points (Lagrange). It holds its first and its last value outside the points.
fn value_at(points: &[(i32, Attributes)], level: i32, index: usize) -> f64 {
    let level = level.clamp(points[0].0, points[points.len() - 1].0);
    let weight = |own: i32| -> f64 {
        let others = points.iter().filter(|point| point.0 != own);
        others
            .map(|point| f64::from(level - point.0) / f64::from(own - point.0))
            .product()
    };
    points
        .iter()
        .map(|point| point.1[index] * weight(point.0))
        .sum()
}

/// The values of a human of the class at three levels. A death knight starts at level 55.
#[rustfmt::skip]
fn class_points(class_index: i32) -> Option<&'static [(i32, Attributes)]> {
    Some(match class_index {
        1 => &[(1, [23.0, 20.0, 22.0, 20.0, 20.0]), (60, [120.0, 80.0, 110.0, 30.0, 45.0]), (80, [174.0, 113.0, 159.0, 36.0, 59.0])],
        2 => &[(1, [22.0, 20.0, 22.0, 20.0, 21.0]), (60, [105.0, 65.0, 100.0, 70.0, 75.0]), (80, [151.0, 90.0, 143.0, 98.0, 105.0])],
        3 => &[(1, [20.0, 23.0, 21.0, 20.0, 21.0]), (60, [55.0, 125.0, 90.0, 65.0, 70.0]), (80, [74.0, 181.0, 128.0, 90.0, 97.0])],
        4 => &[(1, [21.0, 23.0, 21.0, 20.0, 20.0]), (60, [80.0, 130.0, 75.0, 35.0, 50.0]), (80, [113.0, 189.0, 105.0, 43.0, 67.0])],
        5 => &[(1, [20.0, 20.0, 20.0, 22.0, 23.0]), (60, [35.0, 40.0, 50.0, 120.0, 125.0]), (80, [43.0, 51.0, 67.0, 174.0, 181.0])],
        6 => &[(55, [108.0, 73.0, 99.0, 29.0, 42.0]), (80, [175.0, 112.0, 160.0, 35.0, 59.0])],
        7 => &[(1, [21.0, 20.0, 21.0, 21.0, 22.0]), (60, [85.0, 55.0, 95.0, 90.0, 100.0]), (80, [120.0, 74.0, 136.0, 128.0, 143.0])],
        8 => &[(1, [20.0, 20.0, 20.0, 23.0, 22.0]), (60, [30.0, 35.0, 45.0, 125.0, 120.0]), (80, [36.0, 43.0, 59.0, 181.0, 174.0])],
        9 => &[(1, [20.0, 20.0, 21.0, 22.0, 22.0]), (60, [45.0, 50.0, 65.0, 110.0, 115.0]), (80, [59.0, 67.0, 89.0, 159.0, 166.0])],
        11 => &[(1, [21.0, 20.0, 20.0, 22.0, 22.0]), (60, [65.0, 60.0, 70.0, 100.0, 110.0]), (80, [89.0, 82.0, 98.0, 143.0, 159.0])],
        _ => return None,
    })
}

/// The difference from a human, the same at each level. Wrath changed some races.
fn race_offset(race_index: usize) -> Attributes {
    let is_wrath = ACTIVE == ClientProfile::Wrath;
    match (race_index, is_wrath) {
        (1, false) => [3.0, -3.0, 2.0, -3.0, 3.0],
        (1, true) => [3.0, -3.0, 1.0, -3.0, 2.0],
        (2, false) => [2.0, -4.0, 3.0, -1.0, -1.0],
        (2, true) => [5.0, -4.0, 1.0, -1.0, -1.0],
        (3, false) => [-3.0, 5.0, -1.0, 0.0, 0.0],
        (3, true) => [-4.0, 4.0, 0.0, 0.0, 0.0],
        (4, false) => [-1.0, -2.0, 1.0, -2.0, 5.0],
        (4, true) => [-1.0, -2.0, 0.0, -2.0, 5.0],
        (5, false) => [5.0, -5.0, 2.0, -5.0, 2.0],
        (5, true) => [5.0, -4.0, 1.0, -4.0, 2.0],
        (6, false) => [-5.0, 3.0, -1.0, 3.0, 0.0],
        (6, true) => [-5.0, 2.0, 0.0, 3.0, 0.0],
        (7, false) => [1.0, 2.0, 1.0, -4.0, 1.0],
        (7, true) => [1.0, 2.0, 0.0, -4.0, 1.0],
        (8, true) => [-3.0, 2.0, 0.0, 3.0, -2.0],
        (9, true) => [1.0, -3.0, 0.0, 0.0, 2.0],
        _ => [0.0; 5],
    }
}

#[cfg(all(test, not(any(feature = "retail-12-1-5", feature = "client-mists"))))]
#[path = "base_attributes_tests.rs"]
mod tests;
