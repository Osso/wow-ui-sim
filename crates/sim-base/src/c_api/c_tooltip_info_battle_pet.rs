/// Explicit host snapshot; the native upstream writer remains UNKNOWN.
#[derive(Clone, Debug, PartialEq)]
pub struct BattlePetTooltipSnapshot {
    pub species_id: f64,
    pub level: f64,
    pub breed_quality: f64,
    pub max_health: f64,
    pub power: f64,
    pub speed: f64,
    pub name: String,
}
