//! Enum names of Wrath that differ from the shared tables.

use super::EnumDef;
use crate::client_profile::{ACTIVE, ClientProfile};

/// `ItemQualitiesDocumentation.lua:13-21` of Mists, Era and Anniversary names
/// the values 1 and 2 `Standard` and `Good`; Retail, PTR and Forever name them
/// `Common` and `Uncommon` (`missing_enums.lua`). INFERRED for Wrath: it ships
/// no documentation and no vendor use of the names. The other Classic clients
/// take this enum from their generated tables.
const ITEM_QUALITY: EnumDef = (
    "ItemQuality",
    &[
        ("Poor", 0),
        ("Standard", 1),
        ("Good", 2),
        ("Rare", 3),
        ("Epic", 4),
        ("Legendary", 5),
        ("Artifact", 6),
        ("Heirloom", 7),
        ("WoWToken", 8),
    ],
);

/// Registered before `missing_enums.lua`, whose guard then keeps these names.
pub fn classic_enums() -> &'static [EnumDef] {
    match ACTIVE {
        ClientProfile::Wrath => &[ITEM_QUALITY],
        ClientProfile::Mists
        | ClientProfile::Era
        | ClientProfile::Anniversary
        | ClientProfile::Retail
        | ClientProfile::Ptr
        | ClientProfile::WowForever => &[],
    }
}
