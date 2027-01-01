/// Simulator input for one named stick. Coordinates are model inputs only;
/// publishing their Euclidean length is inferred policy, not native verification.
#[derive(Clone, Debug, PartialEq)]
pub struct MappedStick {
    pub config_name: String,
    pub x: f64,
    pub y: f64,
}

/// Ordered sticks for an explicitly configured environment-local snapshot.
/// This is deliberately not a physical device or the full native mapped state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MappedStickSnapshot {
    pub sticks: Vec<MappedStick>,
}
