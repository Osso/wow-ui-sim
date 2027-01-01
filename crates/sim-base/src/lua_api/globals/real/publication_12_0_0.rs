use std::collections::{HashMap, HashSet};

#[derive(Debug)]
pub struct PlainGlobalInputs {
    pub collapsing_star_cost: f64,
    pub raid_marker_system_enabled: bool,
    /// Supplied marker indexes; empty default is simulator policy, not native state.
    pub active_raid_markers: HashSet<i32>,
    pub showing_cloak: bool,
    pub showing_helm: bool,
    /// Known-unit GUIDs, not selected-unit token preferences.
    pub lieutenant_guids: HashSet<String>,
    pub minion_guids: HashSet<String>,
    pub npc_as_player_guids: HashSet<String>,
    pub cast_target_classes: HashMap<String, String>,
    /// (unit GUID, mob GUID) -> explicit lead snapshot. No fabricated thresholds.
    pub threat_lead: HashMap<(String, String), ThreatLeadSnapshot>,
    pub threat_state_restricted: bool,
    /// Explicit one-use gamepad hardware grant; no hardware source is fabricated.
    pub gamepad_cursor_input_available: bool,
}

impl Default for PlainGlobalInputs {
    fn default() -> Self {
        Self {
            collapsing_star_cost: 0.0,
            raid_marker_system_enabled: true,
            active_raid_markers: HashSet::new(),
            showing_cloak: true,
            showing_helm: true,
            lieutenant_guids: HashSet::new(),
            minion_guids: HashSet::new(),
            npc_as_player_guids: HashSet::new(),
            cast_target_classes: HashMap::new(),
            threat_lead: HashMap::new(),
            threat_state_restricted: false,
            gamepad_cursor_input_available: false,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThreatLeadSnapshot {
    pub is_first: bool,
    /// Explicit host category 0..3; native category thresholds remain unverified.
    pub lead_state: u8,
}
