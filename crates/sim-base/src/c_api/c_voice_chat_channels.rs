#[derive(Debug, Clone)]
pub struct VoiceChannel {
    pub name: String,
    pub channel_id: u32,
    pub channel_type: u32,
    pub club_id: String,
    pub stream_id: String,
    pub volume: f64,
    pub is_active: bool,
    pub is_muted: bool,
    pub is_transmitting: bool,
    pub is_transcribing: bool,
    pub members: Vec<VoiceMember>,
}

#[derive(Debug, Clone)]
pub struct VoiceMember {
    pub guid: String,
    pub name: String,
    pub is_local_player: bool,
    pub volume: f64,
    pub is_muted_for_me: bool,
    pub energy: f64,
    pub member_id: u32,
    pub is_active: bool,
    pub is_speaking: bool,
    pub is_muted_for_all: bool,
    pub is_silenced: bool,
}
