//! Slot categories shared by Encounter Journal loot rows and list filtering.

use crate::client_profile::ACTIVE;
use crate::items::ItemInfo;
use crate::lua_api::SimState;
use crate::lua_api::game_data::class_info_by_index;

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

const ARMOR: u8 = 4; // Enum.ItemClass.Armor
const GENERIC: u8 = 0; // Enum.ItemArmorSubclass.Generic
const CLOTH: u8 = 1;
const LEATHER: u8 = 2;
const MAIL: u8 = 3;
const PLATE: u8 = 4;
const CLOAK: u8 = 16; // Enum.InventoryType.IndexCloakType

/// Armor of the type that the class of the player wears.
pub(crate) fn is_preferred_armor_type(sim: &SimState, item: &ItemInfo) -> bool {
    let preferred = preferred_subclass(class_info_by_index(sim.player.class_index).1);
    item.item_class == Some(ARMOR)
        && item.item_subclass.is_some_and(|subclass| {
            subclass == GENERIC
                || subclass == preferred
                || (subclass == CLOTH && item.inventory_type == CLOAK)
        })
}

/// INFERRED: of the loot of a dungeon, only armor of another type is not for the player.
pub(crate) fn is_loot_for_player(sim: &SimState, item: &ItemInfo) -> bool {
    let has_armor_type =
        item.item_class == Some(ARMOR) && matches!(item.item_subclass, Some(CLOTH..=PLATE));
    !has_armor_type || is_preferred_armor_type(sim, item)
}

// INFERRED: derive the scenario preference from playable class armor training.
// The source of the native cached armor preference mask is UNKNOWN (R88h240).
fn preferred_subclass(class: &str) -> u8 {
    match class {
        "WARRIOR" | "PALADIN" | "DEATHKNIGHT" => PLATE,
        "HUNTER" | "SHAMAN" | "EVOKER" => MAIL,
        "ROGUE" | "MONK" | "DRUID" | "DEMONHUNTER" => LEATHER,
        _ => CLOTH,
    }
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
