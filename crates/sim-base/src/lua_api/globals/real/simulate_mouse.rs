#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimulatedMouseButton {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SimulatedMouseInput {
    Down(SimulatedMouseButton),
    Up(SimulatedMouseButton),
    Wheel(f32),
}
