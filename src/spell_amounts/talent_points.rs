//! The amounts that the rank of a talent changes: clean room answers 440 and 441. `tools/talent_points.py` writes the
//! rows. See `docs/specs/tooltip-spell-composition.md`.

use super::AmountKey;
use crate::item_effect_texts::{TALENT_POINTS, find_line};

/// What a talent does to the amount of an effect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Change {
    /// The amount, without the level, the variance and the power of the player.
    Set(f32),
    /// The factor of the usual amount.
    Multiply(f32),
}

/// The rank and the value of a point of a curve.
type Point = (f32, f32);

/// The change of an effect, from 1, by a rank of a talent.
pub(crate) fn change(definition: u32, effect: u32, rank: u32) -> Option<Change> {
    let wanted = AmountKey::Effect(definition, effect);
    let row = find_line(TALENT_POINTS, |key| {
        Some(AmountKey::parse(key)?.cmp(&wanted))
    })?;
    let fields: Vec<&str> = row.split('\t').collect();
    let [operation, curve_type, points] = fields[..] else {
        panic!("not a row of a talent: {row}");
    };
    let points: Vec<Point> = points.split(' ').map(read_point).collect();
    let value = curve_value(curve_type, &points, rank as f32);
    Some(match operation {
        "0" => Change::Set(value),
        "1" => Change::Multiply(value),
        _ => panic!("unknown operation of a talent: {operation}"),
    })
}

fn read_point(text: &str) -> Point {
    let numbers = text.split_once(':');
    numbers
        .and_then(|(rank, value)| Some((rank.parse().ok()?, value.parse().ok()?)))
        .unwrap_or_else(|| panic!("not a point of a curve: {text}"))
}

/// The curves that occur in the data (answer 441).
fn curve_value(curve_type: &str, points: &[Point], rank: f32) -> f32 {
    match (curve_type, points) {
        ("0", [_, _, ..]) => linear(points, rank),
        ("2", [start, middle, end]) => bezier(*start, *middle, *end, rank),
        _ => panic!("no method for a curve of type {curve_type}: {points:?}"),
    }
}

/// A line between two points. The first and the last value stay outside them.
fn linear(points: &[Point], rank: f32) -> f32 {
    let after = points.partition_point(|(at, _)| *at <= rank);
    let Some(end) = points.get(after) else {
        return points[after - 1].1;
    };
    let Some(start) = after.checked_sub(1).map(|before| points[before]) else {
        return end.1;
    };
    start.1 + (end.1 - start.1) * ((rank - start.0) / (end.0 - start.0))
}

/// The formula also continues outside the points.
fn bezier(start: Point, middle: Point, end: Point, rank: f32) -> f32 {
    let part = (rank - start.0) / (end.0 - start.0);
    let rest = 1.0 - part;
    rest * rest * start.1 + 2.0 * rest * part * middle.1 + part * part * end.1
}

#[cfg(test)]
mod tests;
