#[derive(Clone, Debug)]
pub struct DeadlyDebuffInfo {
    pub warning_text: String,
    pub priority: f64,
    pub critical_time_remaining_ms: Option<f64>,
    pub critical_stacks: Option<f64>,
    pub sound_kit_id: Option<u32>,
    pub condition_met: bool,
}
