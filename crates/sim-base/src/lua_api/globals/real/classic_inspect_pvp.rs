//! Honor request of the inspect window on Mists, Era and Anniversary
//! (`Blizzard_InspectUI/{Mists/InspectPVPFrame,Vanilla/InspectHonorFrame}.lua`).

use std::collections::HashMap;

#[derive(Default)]
pub struct ClassicInspect {
    /// Player of the last accepted `NotifyInspect`.
    pub selected_guid: Option<String>,
    pub replied_guid: Option<String>,
    pub honor: HashMap<String, InspectedHonor>,
}

#[derive(Clone, Copy, Default)]
pub struct InspectedHonor {
    /// In the order of the results of `GetInspectHonorData`.
    pub values: [u32; 12],
    pub rank_progress: f64,
}

impl ClassicInspect {
    pub fn has_reply(&self) -> bool {
        self.selected_guid.is_some() && self.selected_guid == self.replied_guid
    }

    pub fn replied_honor(&self) -> InspectedHonor {
        self.selected_guid
            .as_ref()
            .filter(|_| self.has_reply())
            .and_then(|guid| self.honor.get(guid))
            .copied()
            .unwrap_or_default()
    }
}
