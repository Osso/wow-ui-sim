//! Container metadata shared by C_Container queries and bag mutations.

use std::collections::HashMap;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state::SimState;

// INFERRED (R88h73): Retail character bank uses fixed-size purchased tabs.
// Blizzard Ghosts of K'aresh content update notes, 11.2.0, Character Bank Updates.
const CHARACTER_BANK_TAB_IDS: std::ops::RangeInclusive<i32> = 6..=11;
pub(crate) const CHARACTER_BANK_TYPE: i32 = 0;
const BANK_TAB_CAPACITY: i32 = 98;
// Enum.BagIndex.AccountBankTab_1 through AccountBankTab_5 (Retail).
const RETAIL_ACCOUNT_TABS: std::ops::RangeInclusive<i32> = 12..=16;
// Forever BagIndex IDs, published by forever_finite_constants.rs.
const FOREVER_CHARACTER_TABS: std::ops::RangeInclusive<i32> = 6..=14;
const FOREVER_ACCOUNT_TABS: std::ops::RangeInclusive<i32> = 15..=23;
pub(crate) const ACCOUNT_BANK_TYPE: i32 = 2;

// INFERRED pending R88h181: mainline's named bag slots follow the existing
// contiguous profession equipment catalog, rather than aliasing its slots.
pub(crate) const LAST_PROFESSION_SLOT_ID: i32 = 28;
const LEGACY_FIRST_BAG_SLOT: i32 = 20;
const FIRST_CARRIED_BAG_ID: i32 = 1;
const LAST_CARRIED_BAG_ID: i32 = 5;

pub(crate) const fn uses_distinct_profession_slots() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

pub(crate) const fn named_bag_slot(index: i32) -> i32 {
    let first = if uses_distinct_profession_slots() {
        LAST_PROFESSION_SLOT_ID + 1
    } else {
        LEGACY_FIRST_BAG_SLOT
    };
    first + index
}

pub(crate) const fn carried_bag_inventory_slot(bag: i32) -> Option<i32> {
    if uses_distinct_profession_slots() {
        if bag >= FIRST_CARRIED_BAG_ID && bag <= LAST_CARRIED_BAG_ID {
            Some(named_bag_slot(bag - FIRST_CARRIED_BAG_ID))
        } else {
            None
        }
    } else {
        Some(LEGACY_FIRST_BAG_SLOT + bag)
    }
}

pub(crate) fn is_named_bag_slot(slot: i32) -> bool {
    let last = if uses_distinct_profession_slots() {
        named_bag_slot(4)
    } else {
        25
    };
    (named_bag_slot(0)..=last).contains(&slot)
}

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
            (-1, 28),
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
                    inventory_slot: carried_bag_inventory_slot(bag),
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
        if ACTIVE == ClientProfile::Retail && CHARACTER_BANK_TAB_IDS.contains(&bag) {
            return self.fixed_bank_tab_capacity(CHARACTER_BANK_TYPE, bag);
        }
        if ACTIVE == ClientProfile::Retail && RETAIL_ACCOUNT_TABS.contains(&bag) {
            return self.fixed_bank_tab_capacity(ACCOUNT_BANK_TYPE, bag);
        }
        if ACTIVE == ClientProfile::WowForever {
            if let Some(bank) = self.forever_fixed_bank_type(bag) {
                return self.fixed_bank_tab_capacity(bank, bag);
            }
        }
        self.bag_info.get(&bag).map_or(0, |info| info.num_slots)
    }

    pub(crate) fn forever_fixed_bank_type(&self, bag: i32) -> Option<i32> {
        if FOREVER_CHARACTER_TABS.contains(&bag)
            && !self.forever_startup.should_use_player_bags_in_bank
        {
            return Some(CHARACTER_BANK_TYPE);
        }
        if FOREVER_ACCOUNT_TABS.contains(&bag) {
            return Some(ACCOUNT_BANK_TYPE);
        }
        None
    }

    // INFERRED R88h90: Camelot selects the same fixed-tab 14-column
    // BankPanelMixin path as Retail when ShouldUsePlayerBagsInBank is false.
    // Reuse its existing 98-slot fixture; player-bag mode keeps metadata sizes.
    fn fixed_bank_tab_capacity(&self, bank: i32, bag: i32) -> i32 {
        let purchased = self
            .forever_startup
            .purchased_bank_tabs
            .get(&bank)
            .is_some_and(|tabs| tabs.iter().any(|tab| tab.id == bag as u32));
        if purchased { BANK_TAB_CAPACITY } else { 0 }
    }

    pub fn bag_free_slots(&self, bag: i32) -> i32 {
        (1..=self.bag_num_slots(bag))
            .filter(|slot| !self.bag_items.contains_key(&(bag, *slot)))
            .count() as i32
    }
}
