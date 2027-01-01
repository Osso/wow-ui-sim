//! Slot categories shared by Encounter Journal loot rows and list filtering.

use crate::client_profile::ACTIVE;
use crate::items::ItemInfo;
use crate::lua_api::SimState;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::c_encounter_journal_loot::is_preferred_armor_type;

// Retail EncounterJournalDocumentation.lua:311–333, ItemSlotFilterType.
#[repr(i32)]
enum SlotFilter {
    Head = 0,
    Neck = 1,
    Shoulder = 2,
    Cloak = 3,
    Chest = 4,
    Wrist = 5,
    Hand = 6,
    Waist = 7,
    Legs = 8,
    Feet = 9,
    MainHand = 10,
    OffHand = 11,
    Finger = 12,
    Trinket = 13,
    Other = 14,
    NoFilter = 15,
}

pub(crate) fn loot_filter_type(item: Option<&ItemInfo>) -> Option<i32> {
    if ACTIVE.uses_retail_model() {
        return item.map(|item| classify_inventory_type(item.inventory_type) as i32);
    }
    Some(SlotFilter::Head as i32) // Unchanged legacy projection.
}

pub(crate) fn matches_loot_slot(sim: &SimState, item_id: u32, filter: i32) -> bool {
    if !ACTIVE.uses_retail_model() || filter == -1 || filter == SlotFilter::NoFilter as i32 {
        return true;
    }
    loot_filter_type(sim.item_info(item_id)) == Some(filter)
}

fn classify_inventory_type(inventory_type: u8) -> SlotFilter {
    // VERIFIED R88h243: Head, Wrist, Trinket, Main Hand, Off Hand and type 0.
    // INFERRED: unmeasured known types follow the original menu's slot labels.
    match inventory_type {
        1 => SlotFilter::Head,
        2 => SlotFilter::Neck,
        3 => SlotFilter::Shoulder,
        5 | 20 => SlotFilter::Chest, // chest and robe
        6 => SlotFilter::Waist,
        7 => SlotFilter::Legs,
        8 => SlotFilter::Feet,
        9 => SlotFilter::Wrist,
        10 => SlotFilter::Hand,
        11 => SlotFilter::Finger,
        12 => SlotFilter::Trinket,
        16 => SlotFilter::Cloak,
        13 | 15 | 17 | 21 | 26 => SlotFilter::MainHand,
        14 | 22 | 23 => SlotFilter::OffHand, // shield, off-hand weapon and held item
        _ => SlotFilter::Other,
    }
}
