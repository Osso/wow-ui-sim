use std::collections::HashMap;

/// One played aura sound, in playback order.
#[derive(Clone, Debug, PartialEq)]
pub struct AuraSoundPlayback {
    pub aura_sound_id: u32,
    pub trigger: u32,
    pub unit_token: String,
    pub spell_id: u32,
    pub aura_instance_id: i32,
    pub sound_file_name: Option<String>,
    pub sound_file_id: Option<u32>,
    pub output_channel: Option<String>,
}

/// aura instance id -> (spell id, applications)
pub type UnitAuraSnapshot = HashMap<i32, (u32, i32)>;
