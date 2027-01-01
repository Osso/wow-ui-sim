#[derive(Debug, Clone, Default)]
pub struct VoiceSession {
    pub capture_listens_to_local_user: Option<bool>,
    pub discovery_pending: bool,
    pub silenced: bool,
    pub parental_muted: bool,
}
