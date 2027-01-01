/// World X (to the north) and Y (to the west) in yards, or a UI position.
pub type Point = (f32, f32);

pub fn single((x, y): (f64, f64)) -> Point {
    (x as f32, y as f32)
}
