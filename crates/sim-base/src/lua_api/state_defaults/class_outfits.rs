//! The default items of a class and specialization, at the item level of the default Paladin.
//! See `docs/specs/client-item-tables.md`.

use super::CLIENT_ITEMS;
use crate::client_profile::{ACTIVE, ClientProfile};
use std::collections::HashMap;

type Worn = &'static [(i32, u32)];

/// The slots that hold weapons. They change together.
pub(in crate::lua_api) const HAND_SLOTS: [i32; 3] = [16, 17, 18];

struct Outfit {
    armor: Worn,
    hands: Worn,
}

/// The default items of the player. A client without a list for the classes has the items of the
/// Paladin for all of them.
pub(in crate::lua_api) fn outfit(class: i32, specialization: i32) -> HashMap<i32, u32> {
    let mut items: HashMap<i32, u32> = CLIENT_ITEMS.armor.iter().copied().collect();
    let own = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => {
            items.extend(retail_armor(class));
            retail_hands(class, specialization)
        }
        ClientProfile::WowForever => {
            let own = forever_outfit(class);
            items.extend(own.armor.iter().copied());
            own.hands
        }
        _ => CLIENT_ITEMS.hands,
    };
    items.extend(own.iter().copied());
    items
}

/// The class sets of one raid. The nine items of a set have consecutive IDs in this order of slots.
fn retail_armor(class: i32) -> impl Iterator<Item = (i32, u32)> {
    const SLOTS: [i32; 9] = [15, 9, 6, 3, 7, 1, 10, 8, 5];
    const FIRST_ITEMS: [u32; 13] = [
        211979, // Warsculptor
        211988, // Entombed Seraph
        212015, // Lightless Scavenger
        212033, // K'areshi Phantom
        212078, // Living Luster
        211997, // Exhumed Centurion
        212006, // Forgotten Reservoir
        212087, // Violet Rebirth
        212069, // Hexflame Coven
        212042, // Gatecrasher
        212051, // Greatlynx
        212060, // Hypogeal Nemesis
        212024, // Destroyer
    ];
    let index = usize::try_from(class - 1).ok();
    let first = index.and_then(|index| FIRST_ITEMS.get(index).copied());
    let items = first.map(|first| SLOTS.into_iter().zip(first..));
    items.into_iter().flatten()
}

/// The "Earthen" weapons of item level 610.
fn retail_hands(class: i32, specialization: i32) -> Worn {
    const GREATSWORD: Worn = &[(16, 229176)];
    const STAFF: Worn = &[(16, 229186)]; // Scallywag's Greatstaff, for casters
    const ROD: Worn = &[(16, 229187)]; // Deckhand's Rod, for melee
    const DAGGERS: Worn = &[(16, 229182), (17, 229183)];
    const MACE_AND_SHIELD: Worn = &[(16, 229178), (17, 229175)];
    match (class, specialization) {
        (1, 2) => &[(16, 229176), (17, 229177)], // Fury: greatsword and greataxe
        (1, 3) => CLIENT_ITEMS.hands,            // Protection: sword and shield
        (1, _) | (2, 3) | (6, 2 | 3) => GREATSWORD,
        (2, 1) | (7, 1 | 3) => MACE_AND_SHIELD,
        (3, 3) => &[(16, 229172)],               // Survival: halberd
        (3, _) => &[(16, 229189)],               // Bow
        (4, 2) => &[(16, 229167), (17, 229167)], // Outlaw: cleavers
        (4, _) => DAGGERS,
        (6, _) => &[(16, 229177)],                // Blood: greataxe
        (7, _) => &[(16, 229167), (17, 229179)],  // Enhancement: cleaver and cudgel
        (10, 3) => &[(16, 229184), (17, 229184)], // Windwalker: knuckles
        (10, 1) | (11, 2 | 3) => ROD,
        (12, _) => &[(16, 229185), (17, 229185)], // Warglaives
        (5 | 8 | 9 | 10 | 11 | 13, _) => STAFF,
        _ => CLIENT_ITEMS.hands,
    }
}

/// Items for level 20, as the outfit of the Paladin. This client has no specializations.
fn forever_outfit(class: i32) -> Outfit {
    // Dark Leather Tunic, Cured Leather Belt, Dark Leather Pants, Cured Leather Bracers
    const LEATHER: Worn = &[(5, 2317), (6, 1849), (7, 5961), (9, 1850)];
    // Gray Woolen Robe, Wise Man's Belt, Heavy Woolen Pants, Thick Cloth Bracers
    const CLOTH: Worn = &[(5, 2585), (6, 4786), (7, 4316), (9, 3598)];
    // Long Staff, Burning Wand
    const STAFF_AND_WAND: Worn = &[(16, 928), (18, 5210)];
    let (armor, hands): (Worn, Worn) = match class {
        // Battle Axe, Heavy Recurve Bow
        3 => (LEATHER, &[(16, 926), (18, 3027)]),
        // Deadly Bronze Poniard, Pearl-handled Dagger
        4 => (LEATHER, &[(16, 3490), (17, 5540)]),
        5 | 8 | 9 => (CLOTH, STAFF_AND_WAND),
        7 => (LEATHER, CLIENT_ITEMS.hands),
        11 => (LEATHER, &[(16, 928)]),
        _ => (&[], CLIENT_ITEMS.hands),
    };
    Outfit { armor, hands }
}
