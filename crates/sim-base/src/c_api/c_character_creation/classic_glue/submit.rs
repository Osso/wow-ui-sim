use crate::client_profile::{ACTIVE, ClientProfile};

/// Characters the simulated server allows on its realm. A native client gets
/// this number from the server (VERIFIED Mists). INFERRED values:
/// `CHARACTER_SELECT_MAX_CHARACTERS` of the client's own screen.
pub fn server_character_limit() -> usize {
    if ACTIVE == ClientProfile::Mists {
        11
    } else {
        9
    }
}
