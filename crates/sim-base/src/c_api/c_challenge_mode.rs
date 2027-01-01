use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum KeystoneLocation {
    Bag(i32, i32),
    Equipment(i32),
}

#[derive(Debug, Default)]
pub struct KeystoneState {
    pub receptacle_guid: Option<String>,
    /// Selected item instance; `None` represents no selected keystone.
    pub selected_guid: Option<String>,
    /// INFERRED simulator cache for the resolved item behind the selected GUID.
    pub selected_item_id: Option<u32>,
    pub selected_location: Option<KeystoneLocation>,
    pub selected_mode: Option<i32>,
    /// Bag slot of a removed keystone that the cursor holds while it stays locked there.
    pub cursor_location: Option<KeystoneLocation>,
    /// Host-supplied result of the keystone cursor-staging permission gate.
    /// INFERRED: without a supplied result the gate permits.
    pub cursor_stage_permission: Option<bool>,
    /// INFERRED (R88z.z1 simulator mapping): empty-default detail lookups for the selected key.
    pub slotted_tooltip_input: Option<crate::c_api::SlottedKeystoneTooltipInput>,
    pub item_modifiers: BTreeMap<KeystoneLocation, (u32, Vec<(u32, u32)>)>,
    pub current_map_selector: Option<u32>,
    pub reason_one_locks: BTreeSet<KeystoneLocation>,
    pub other_locks: BTreeSet<KeystoneLocation>,
    pub native_locks: BTreeSet<KeystoneLocation>,
}

impl KeystoneState {
    pub fn is_locked(&self, location: KeystoneLocation) -> bool {
        self.reason_one_locks.contains(&location)
            || self.other_locks.contains(&location)
            || self.native_locks.contains(&location)
    }
}

/// Host-supplied result of the most recently completed challenge.
#[derive(Debug, Clone, Default)]
pub struct ChallengeCompletionInfo {
    pub map_challenge_mode_id: i32,
    pub level: i32,
    /// Completion time in milliseconds, as consumed by ChallengesUI.
    pub time: f64,
    pub on_time: bool,
    pub keystone_upgrade_levels: i32,
    pub practice_run: bool,
    pub old_overall_dungeon_score: Option<f64>,
    pub new_overall_dungeon_score: Option<f64>,
    pub is_map_record: bool,
    pub is_affix_record: bool,
    pub is_eligible_for_score: bool,
    pub members: Vec<ChallengeCompletionMember>,
}

#[derive(Debug, Clone)]
pub struct ChallengeCompletionMember {
    pub member_guid: String,
    pub name: String,
}

/// Whether the slot is unlocked now and still holds an item.
pub fn release_selection_lock(
    sim: &mut crate::lua_api::SimState,
    location: KeystoneLocation,
) -> bool {
    let was_locked = sim.keystone.is_locked(location);
    sim.keystone.reason_one_locks.remove(&location);
    was_locked && !sim.keystone.is_locked(location) && location_exists(sim, location)
}

/// The cursor no longer holds a removed keystone.
pub(crate) fn release_cursor_keystone(sim: &mut crate::lua_api::SimState) {
    if let Some(location) = sim.keystone.cursor_location.take() {
        release_selection_lock(sim, location);
    }
}

pub fn location_exists(sim: &crate::lua_api::SimState, location: KeystoneLocation) -> bool {
    match location {
        KeystoneLocation::Bag(bag, slot) => sim.inventory().get_bag_item(bag, slot).is_some(),
        KeystoneLocation::Equipment(slot) => {
            sim.player.equipped_items.contains_key(&slot)
                || sim
                    .bag_info
                    .values()
                    .any(|bag| bag.inventory_slot == Some(slot) && bag.item_id.is_some())
        }
    }
}
