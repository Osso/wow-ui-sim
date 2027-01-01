//! Scenario-backed dual-specialization lifecycle for Camelot.

use crate::c_api::forever_talents::ForeverTalentState;

// WM99: flags of the loaded combat config records, separate from the active tab.
const PRIMARY_FOR_SPEC: u32 = 1;
pub const SECONDARY_FOR_SPEC: u32 = 8;

impl ForeverTalentState {
    pub fn combat_config_id_for_group(&self, group: i32) -> Option<i32> {
        let flag = if group == 1 {
            PRIMARY_FOR_SPEC
        } else {
            SECONDARY_FOR_SPEC
        };
        self.loaded_configs
            .iter()
            .find(|config| config.is_combat && config.combat_flags & flag != 0)
            .map(|config| config.id)
    }

    #[cfg(feature = "client-wowforever")]
    pub fn spec_group_count(&self) -> u32 {
        1 + u32::from(self.combat_config_id_for_group(2).is_some_and(|id| id > 0))
    }
}
