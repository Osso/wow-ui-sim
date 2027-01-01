//! The current Inspect honor reply (R88h145: Forever; Retail inferred).

use std::collections::HashMap;

#[derive(Default)]
pub struct InspectHonor {
    pub selected_guid: Option<String>,
    pub replies: HashMap<String, HonorReply>,
}

#[derive(Clone, Copy, Default)]
pub struct HonorReply {
    pub today_kills: u32,
    pub lifetime_kills: u32,
    pub rank: u32,
    #[cfg(feature = "client-wowforever")]
    pub progress: u32,
    #[cfg(feature = "client-wowforever")]
    pub next_rank: u32,
    #[cfg(feature = "retail-12-1-5")]
    pub third: u32,
    #[cfg(feature = "retail-12-1-5")]
    pub sixth: u32,
}

impl InspectHonor {
    pub fn current_reply(&self) -> HonorReply {
        self.selected_guid
            .as_ref()
            .and_then(|guid| self.replies.get(guid))
            .copied()
            .unwrap_or_default()
    }
}
