/// LossOfControlData from each supported profile's pinned documentation.
#[derive(Clone, Debug)]
pub struct ActiveLossOfControlData {
    pub loc_type: String,
    pub spell_id: f64,
    pub display_text: String,
    pub icon_texture: f64,
    pub start_time: Option<f64>,
    pub time_remaining: Option<f64>,
    pub duration: Option<f64>,
    pub lockout_school: f64,
    pub priority: f64,
    pub display_type: f64,
    pub aura_instance_id: Option<f64>,
}
