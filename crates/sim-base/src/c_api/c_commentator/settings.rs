#[derive(Debug, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub mode: i32,
    pub forced_horizontal_convergence_distance: f64,
    pub forced_horizontal_convergence_ms: f64,
    pub exclude_distance: f64,
    pub hardlock_weight: f64,
    pub horizontal_smoothing_angle: f64,
    pub look_at_lerp_amount: f64,
    pub max_players_per_team: u32,
    pub max_teams: u32,
    pub horizontal_hold_ms: f64,
    pub vertical_hold_ms: f64,
    pub horizontal_smoothing_ms: f64,
    pub vertical_smoothing_ms: f64,
    pub map_count: u32,
    pub position_lerp_amount: f64,
    pub softlock_weight: f64,
    pub speed_factor: f64,
    pub camera_collision: bool,
    pub smooth_follow: bool,
    pub use_smart_camera: bool,
    pub smart_camera_locked: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: 0,
            forced_horizontal_convergence_distance: 8.0,
            forced_horizontal_convergence_ms: 2_000.0,
            exclude_distance: 0.0,
            hardlock_weight: 0.0,
            horizontal_smoothing_angle: std::f64::consts::FRAC_1_SQRT_2,
            look_at_lerp_amount: 0.04,
            max_players_per_team: 0,
            max_teams: 0,
            horizontal_hold_ms: 500.0,
            vertical_hold_ms: 500.0,
            horizontal_smoothing_ms: 4_000.0,
            vertical_smoothing_ms: 2_000.0,
            map_count: 0,
            position_lerp_amount: 0.04,
            softlock_weight: 0.0,
            speed_factor: 1.0,
            camera_collision: true,
            smooth_follow: false,
            use_smart_camera: true,
            smart_camera_locked: false,
        }
    }
}
