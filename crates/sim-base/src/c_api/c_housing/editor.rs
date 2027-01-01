pub const MODE_BASIC: i32 = 1;
pub const GENERIC_FAILURE: i32 = 37;

#[derive(Clone, Debug)]
pub struct EditorState {
    pub status_available: bool,
    pub availability: i32,
    pub mode_availability: [i32; 7],
    pub default_mode: i32,
    pub pending_mode: Option<i32>,
}

impl Default for EditorState {
    fn default() -> Self {
        // INFERRED: unconfigured editor denies requests; no native default claim.
        Self {
            status_available: false,
            availability: GENERIC_FAILURE,
            mode_availability: [GENERIC_FAILURE; 7],
            default_mode: MODE_BASIC,
            pending_mode: None,
        }
    }
}
