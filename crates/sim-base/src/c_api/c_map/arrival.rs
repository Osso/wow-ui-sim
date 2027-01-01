//! Moves the player to a world position. See `docs/specs/classic-flight-master.md`.
use super::assignment_choice::Point;

/// A world position and the `AreaTable` ID of its ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldPlace {
    pub continent: i32,
    pub world: Point,
    pub area: i32,
}
