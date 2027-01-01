use crate::client_profile::{ACTIVE, ClientProfile};

/// Wrath has no arrow script, and there Up and Down recall the history also without Alt.
pub const HAS_ARROW_SCRIPT: bool = !matches!(ACTIVE, ClientProfile::Wrath);
