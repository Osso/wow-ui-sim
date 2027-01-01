//! Click notifications presented to the simulator's Glue host (clean-room 549).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveEventClick {
    Banner(i32),
    Popup(i32),
}
