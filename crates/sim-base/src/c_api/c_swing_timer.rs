pub const SWING_TYPES: usize = 3;

#[derive(Debug, Clone, Default)]
pub struct SwingRangeState {
    pub enabled: [bool; SWING_TYPES],
    pub observations: [Option<(String, bool)>; SWING_TYPES],
}
