use std::collections::HashMap;
use std::collections::HashSet;

/// Host quest inputs. Log rows and map-task rows retain their supplied order.
#[derive(Default)]
pub struct QuestScenario {
    pub entries: Vec<QuestLogEntry>,
    /// The separate simulator acceptance log, an ordered subset of rich rows.
    pub accepted_quest_ids: Vec<u32>,
    pub map_tasks: Vec<QuestLogEntry>,
    pub completed: HashSet<i32>,
    pub descriptions: HashMap<i32, String>,
    pub objectives: HashMap<i32, crate::c_api::quest_objectives::QuestObjectiveProgress>,
}

impl QuestScenario {
    pub fn validate(&self) -> crate::Result<()> {
        for rows in [&self.entries, &self.map_tasks] {
            let mut ids = HashSet::new();
            for row in rows {
                if row.quest_id <= 0 || !ids.insert(row.quest_id) {
                    return Err(crate::Error::Other(format!(
                        "invalid or duplicate quest ID {}",
                        row.quest_id
                    )));
                }
            }
        }
        let mut accepted = HashSet::new();
        for &id in &self.accepted_quest_ids {
            let represented = self.entries.iter().any(|row| row.quest_id as u32 == id);
            if !accepted.insert(id) || !represented {
                return Err(crate::Error::Other(format!(
                    "invalid or duplicate accepted quest ID {id}"
                )));
            }
        }
        Ok(())
    }
}

pub use super::interaction_npc::NpcIdentity;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub use super::state_types::CursorInfo;
#[cfg(feature = "explicit-stat-inputs")]
#[cfg(test)]
pub use super::state_types::EffectiveAttackPower;
#[cfg(test)]
pub use super::state_types::EquippedItem;
pub use super::state_types::LootRollEligibility;
pub use super::state_types::LootRollInfo;
pub use super::state_types::LootRollTexture;
pub use super::state_types::LootSlot;
pub use super::state_types::MacroInfo;
pub use super::state_types::PlayerState;
#[cfg(test)]
pub use super::state_types::SEEDED_LOCAL_CHARACTER_GUID;
#[cfg(test)]
pub use super::state_types::SecondaryPowerState;
pub use super::state_types::WorldState;
pub mod shapeshift_forms;
pub(crate) use shapeshift_forms::FormRefusal;
pub mod sim_state;
pub mod support_types;
#[cfg(not(modern_retail_api))]
pub use super::sim_substates::BattlefieldStatus;
pub use super::sim_substates::PetOrder;
pub use super::sim_substates::PetSpell;
pub use super::sim_substates::PetState;
pub use super::sim_substates::PetVitals;
pub use super::sim_substates::QuestLogEntry;
pub use sim_state::SimState;
pub use support_types::*;
