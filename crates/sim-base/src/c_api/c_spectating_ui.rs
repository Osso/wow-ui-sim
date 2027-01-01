use std::collections::HashMap;

/// What the server told about the spectated player. `SimState::spectating` says whether there is one.
#[derive(Debug, Default)]
pub struct SpectateState {
    pub target_name: String,
    pub item_ids: Vec<u32>,
    /// Quality of the spell item in each inventory slot.
    pub item_qualities: HashMap<i32, u8>,
    /// The requests for another player: `true` for the next one.
    pub change_requests: Vec<bool>,
}
