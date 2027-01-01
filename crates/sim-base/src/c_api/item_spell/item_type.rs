//! Retail equipped-item type matching over supplied equipment and generated DB2 names.

use crate::client_profile::{ACTIVE, ClientProfile};

// WM29: ordered native tokens; a localized value at an earlier index wins.
pub const TOKENS: [&str; 35] = [
    "INVTYPE_NON_EQUIP_IGNORE",
    "INVTYPE_HEAD",
    "INVTYPE_NECK",
    "INVTYPE_SHOULDER",
    "INVTYPE_BODY",
    "INVTYPE_CHEST",
    "INVTYPE_WAIST",
    "INVTYPE_LEGS",
    "INVTYPE_FEET",
    "INVTYPE_WRIST",
    "INVTYPE_HAND",
    "INVTYPE_FINGER",
    "INVTYPE_TRINKET",
    "INVTYPE_WEAPON",
    "INVTYPE_SHIELD",
    "INVTYPE_RANGED",
    "INVTYPE_CLOAK",
    "INVTYPE_2HWEAPON",
    "INVTYPE_BAG",
    "INVTYPE_TABARD",
    "INVTYPE_ROBE",
    "INVTYPE_WEAPONMAINHAND",
    "INVTYPE_WEAPONOFFHAND",
    "INVTYPE_HOLDABLE",
    "INVTYPE_AMMO",
    "INVTYPE_THROWN",
    "INVTYPE_RANGEDRIGHT",
    "INVTYPE_QUIVER",
    "INVTYPE_RELIC",
    "INVTYPE_PROFESSION_TOOL",
    "INVTYPE_PROFESSION_GEAR",
    "INDEX_EQUIPABLESPELL_OFFENSIVE_TYPE",
    "INDEX_EQUIPABLESPELL_UTILITY_TYPE",
    "INDEX_EQUIPABLESPELL_DEFENSIVE_TYPE",
    "INDEX_EQUIPABLESPELL_WEAPON_TYPE",
];

/// Equip location of an item with this `Enum.InventoryType` value. Type 0, an item that cannot be
/// equipped, is a normal entry of the list (clean room answer 228: VERIFIED on Retail, PTR, Forever
/// and Mists, INFERRED on Era and Anniversary). Wrath has an empty text for it (INFERRED). A type
/// outside the list has an empty text; the native result is UNKNOWN.
pub fn equip_location_token(inventory_type: u8) -> &'static str {
    if inventory_type == 0 && ACTIVE == ClientProfile::Wrath {
        return "";
    }
    TOKENS
        .get(usize::from(inventory_type))
        .copied()
        .unwrap_or("")
}
