//! Click notifications presented to the simulator's Glue host.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveEventClick {
    Banner(i32),
    Popup(i32),
}
