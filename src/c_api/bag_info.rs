//! Container metadata shared by C_Container queries and bag mutations.

use std::collections::HashMap;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state::SimState;

// INFERRED (R88h73): Retail character bank uses fixed-size purchased tabs.
// Blizzard Ghosts of K'aresh content update notes, 11.2.0, Character Bank Updates.
const CHARACTER_BANK_TAB_IDS: std::ops::RangeInclusive<i32> = 6..=11;
const CHARACTER_BANK_TYPE: i32 = 0;
const CHARACTER_BANK_TAB_CAPACITY: i32 = 98;
// Existing simulator Classic bank capacity (not a verified Camelot value).
const CLASSIC_BASE_BANK_CAPACITY: i32 = 28;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BagInfo {
    pub num_slots: i32,
    pub family: i32,
    pub name: Option<String>,
    pub inventory_slot: Option<i32>,
    pub item_id: Option<u32>,
    pub hyperlink: Option<String>,
    /// Identity of an equipped bag when no equipment item represents it.
    pub owned_identity: Option<u64>,
}

impl BagInfo {
    pub fn default_bags() -> HashMap<i32, Self> {
        let mut bags = HashMap::new();
        for (bag, num_slots) in [
            (-4, 7),
            (-1, CLASSIC_BASE_BANK_CAPACITY),
            (0, 16),
            (1, 16),
            (2, 16),
            (3, 16),
            (4, 16),
            (5, 0),
        ] {
            bags.insert(
                bag,
                Self {
                    num_slots,
                    family: 0,
                    name: (bag == 0).then(|| "Backpack".to_string()),
                    inventory_slot: Some((20 + bag).max(0)),
                    item_id: None,
                    hyperlink: None,
                    owned_identity: None,
                },
            );
        }
        bags
    }
}

impl SimState {
    /// Modern character bank capacities follow ownership; ordinary bags use their metadata.
    pub fn bag_num_slots(&self, bag: i32) -> i32 {
        if CHARACTER_BANK_TAB_IDS.contains(&bag) {
            if ACTIVE == ClientProfile::Retail {
                return self.character_bank_tab_capacity(bag);
            }
            if ACTIVE == ClientProfile::WowForever {
                return self.forever_character_bank_capacity(bag);
            }
        }
        self.bag_info.get(&bag).map_or(0, |info| info.num_slots)
    }

    fn character_bank_tab_owned(&self, bag: i32) -> bool {
        self.forever_startup
            .purchased_bank_tabs
            .get(&CHARACTER_BANK_TYPE)
            .is_some_and(|tabs| tabs.iter().any(|tab| tab.id == bag as u32))
    }

    fn character_bank_tab_capacity(&self, bag: i32) -> i32 {
        if self.character_bank_tab_owned(bag) {
            CHARACTER_BANK_TAB_CAPACITY
        } else {
            0
        }
    }

    fn forever_character_bank_capacity(&self, bag: i32) -> i32 {
        if !self.character_bank_tab_owned(bag) {
            return 0;
        }
        self.bag_info.get(&bag).map_or_else(
            || {
                if bag == *CHARACTER_BANK_TAB_IDS.start() {
                    CLASSIC_BASE_BANK_CAPACITY
                } else {
                    0
                }
            },
            |info| info.num_slots,
        )
    }

    /// INFERRED R88h99: Camelot bank tab ownership and actual bag size are
    /// independent. The first character tab uses the existing classic bank
    /// container capacity; equipped/supplied bags carry their own sizes.
    pub(crate) fn sync_forever_character_bank_bags(
        &mut self,
        bank: i32,
        tabs: &[crate::c_api::forever_startup::BankTabData],
        capacities: &HashMap<i32, i32>,
    ) {
        if ACTIVE != ClientProfile::WowForever || bank != CHARACTER_BANK_TYPE {
            return;
        }
        for id in CHARACTER_BANK_TAB_IDS {
            let owned = tabs.iter().any(|tab| tab.id == id as u32);
            if !owned {
                self.bag_info.remove(&id);
                continue;
            }
            if let Some(&slots) = capacities.get(&id) {
                self.set_forever_bank_bag_capacity(id, slots);
            }
        }
    }

    fn set_forever_bank_bag_capacity(&mut self, id: i32, slots: i32) {
        let info = self.bag_info.entry(id).or_insert_with(|| BagInfo {
            num_slots: 0,
            family: 0,
            name: None,
            inventory_slot: None,
            item_id: None,
            hyperlink: None,
            owned_identity: None,
        });
        info.num_slots = slots;
    }

    pub fn bag_free_slots(&self, bag: i32) -> i32 {
        (1..=self.bag_num_slots(bag))
            .filter(|slot| !self.bag_items.contains_key(&(bag, *slot)))
            .count() as i32
    }
}
