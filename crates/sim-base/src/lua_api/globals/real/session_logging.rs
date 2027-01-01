/// Chat and combat log toggles held in `SimState.session_logging`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SessionLogging {
    pub chat: bool,
    pub combat: bool,
}
