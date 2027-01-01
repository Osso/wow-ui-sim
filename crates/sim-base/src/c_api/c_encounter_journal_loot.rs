use crate::items::ItemInfo;
use crate::lua_api::SimState;
use crate::lua_api::game_data::class_info_by_index;

const ARMOR: u8 = 4; // Enum.ItemClass.Armor
const GENERIC: u8 = 0; // Enum.ItemArmorSubclass.Generic
const CLOTH: u8 = 1;
const LEATHER: u8 = 2;
const MAIL: u8 = 3;
const PLATE: u8 = 4;
const CLOAK: u8 = 16; // Enum.InventoryType.IndexCloakType

/// Armor of the type that the class of the player wears.
pub fn is_preferred_armor_type(sim: &SimState, item: &ItemInfo) -> bool {
    let preferred = preferred_subclass(class_info_by_index(sim.player.class_index).1);
    item.item_class == Some(ARMOR)
        && item.item_subclass.is_some_and(|subclass| {
            subclass == GENERIC
                || subclass == preferred
                || (subclass == CLOTH && item.inventory_type == CLOAK)
        })
}

/// INFERRED: of the loot of a dungeon, only armor of another type is not for the player.
pub fn is_loot_for_player(sim: &SimState, item: &ItemInfo) -> bool {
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
