//! Garrison landing-page query backed by a neutral host input.

pub mod architect;
pub mod buildings;

pub const EMPTY_GARRISON_TYPE: u32 = 0;

#[derive(Clone, Debug)]
pub struct GarrisonLandingPage {
    /// Host-supplied type; no selection or lifecycle is modeled.
    pub garrison_type: Option<u32>,
    /// Host-supplied flags keyed by the low byte of the garrison type.
    pub minimap_button_records: std::collections::HashMap<u8, bool>,
    /// INFERRED host input for PlayerCondition 105386; no evaluator is modeled.
    pub player_condition_105386: bool,
    /// INFERRED to be the covenant ID; the native predicate checks for nonzero.
    pub player_state_value: u32,
    /// Host-observed WoD report availability and ownership, not a level heuristic.
    pub has_shipyard: bool,
    pub follower_counts: std::collections::HashMap<u32, u32>,
    pub invasion_available: bool,
    pub ability_counters: std::collections::HashMap<(u32, u32), FollowerAbilityCounter>,
    pub architect: Option<architect::ArchitectSnapshot>,
}

impl Default for GarrisonLandingPage {
    fn default() -> Self {
        Self {
            // INFERRED: the neutral host input starts at the empty-path type.
            garrison_type: Some(EMPTY_GARRISON_TYPE),
            minimap_button_records: std::collections::HashMap::new(),
            // INFERRED: 105386 is inactive until the host supplies its result.
            player_condition_105386: false,
            // INFERRED: the neutral player-state input is zero.
            player_state_value: 0,
            has_shipyard: false,
            follower_counts: Default::default(),
            invasion_available: false,
            ability_counters: Default::default(),
            architect: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct FollowerAbilityCounter {
    pub icon: u32,
    pub is_specialization: bool,
}

impl GarrisonLandingPage {
    pub fn follower_count(&self, follower_type: u32) -> u32 {
        self.follower_counts
            .get(&follower_type)
            .copied()
            .unwrap_or(0)
    }
}
