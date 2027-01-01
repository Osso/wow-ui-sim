#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExceptionReport {
    pub description: String,
    pub summary: String,
    pub lua_frames_to_skip: u32,
}
