//! The items of the default data, one list per client.
//! See `docs/specs/client-item-tables.md`: each ID must have a row in the table of its client.

use super::{DEFAULT_HEIRLOOMS, DEFAULT_WARBAND_SCENES, HeirloomSeed, WarbandSceneSeed, heirloom};
use crate::client_profile::{ACTIVE, ClientProfile};

pub(in crate::lua_api) struct ClientItems {
    /// Inventory slot and item of the default Paladin, without the hands. `class_outfits` has the
    /// items of the other classes.
    pub armor: &'static [(i32, u32)],
    /// Slot and item of the hands. A Protection Paladin needs a shield for his spells.
    pub hands: &'static [(i32, u32)],
    /// Bags 1 to 4.
    pub carried_bags: [u32; 4],
    /// Item and whether the player collected it.
    pub toys: &'static [(u32, bool)],
    pub(super) heirlooms: &'static [HeirloomSeed],
    pub(super) warband_scenes: &'static [WarbandSceneSeed],
    /// Item and item level of the two auction house rows.
    pub auctions: [(u32, i32); 2],
    /// Subject and item of the third mail of the shipped scenario.
    pub mail_gift: (&'static str, u32),
}

pub(in crate::lua_api) static CLIENT_ITEMS: &ClientItems = match ACTIVE {
    ClientProfile::Retail | ClientProfile::Ptr => &RETAIL,
    ClientProfile::WowForever => &FOREVER,
    ClientProfile::Mists => &MISTS,
    ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary => &ERA_AND_WRATH,
};

static RETAIL: ClientItems = ClientItems {
    armor: RETAIL_PLATE,
    // Earthen Landlubber's Sword and Shield
    hands: &[(16, 229169), (17, 229174)],
    carried_bags: [4500, 21841, 4500, 21841],
    toys: RETAIL_TOYS,
    heirlooms: &DEFAULT_HEIRLOOMS,
    warband_scenes: &DEFAULT_WARBAND_SCENES,
    auctions: [(210935, 70), (122245, 50)], // Aqirite, Polished Helm of Valor
    mail_gift: ("A gift from Northrend", 36916), // Cobalt Bar
};

static FOREVER: ClientItems = ClientItems {
    armor: FOREVER_OUTFIT,
    hands: &[(16, 2848), (17, 2217)], // Bronze Mace, Rectangular Shield
    carried_bags: [4500; 4],
    toys: &[],
    // The Heirloom and WarbandScene tables of this client have no rows.
    heirlooms: &[],
    warband_scenes: &[],
    auctions: [(159, 5), (5314, 20)], // Refreshing Spring Water, Boar Hunter's Cape
    mail_gift: ("A gift from the mines", 2835), // Rough Stone
};

static MISTS: ClientItems = ClientItems {
    hands: &[(16, 17075), (17, 17106)], // Vis'kag the Bloodletter, Malistar's Defender
    toys: MISTS_TOYS,
    heirlooms: &MISTS_HEIRLOOMS,
    ..ERA_AND_WRATH
};

static ERA_AND_WRATH: ClientItems = ClientItems {
    armor: JUDGEMENT,
    hands: &[(16, 17182)], // Sulfuras, Hand of Ragnaros
    carried_bags: [4500; 4],
    toys: &[],
    heirlooms: &[],
    warband_scenes: &DEFAULT_WARBAND_SCENES,
    auctions: CLASSIC_AUCTIONS,
    mail_gift: ("Spare stones", 2835), // Rough Stone
};

/// Refreshing Spring Water and Gnoll Casting Gloves. The classic browse rows have no item level.
const CLASSIC_AUCTIONS: [(u32, i32); 2] = [(159, 0), (892, 0)];

/// The Mists originals of seven Retail rows. They have no upgrades.
/// UNKNOWN: the native maximum level; 80 is the level of the expansion that added them.
const MISTS_HEIRLOOMS: [HeirloomSeed; 7] = [
    mists_heirloom(
        42949,
        "Polished Spaulders of Valor",
        "INVTYPE_SHOULDER",
        135061,
    ),
    mists_heirloom(
        48685,
        "Polished Breastplate of Valor",
        "INVTYPE_CHEST",
        132738,
    ),
    mists_heirloom(
        42984,
        "Preened Ironfeather Shoulders",
        "INVTYPE_SHOULDER",
        135037,
    ),
    mists_heirloom(48691, "Tattered Dreadmist Robe", "INVTYPE_ROBE", 132690),
    mists_heirloom(42944, "Balanced Heartseeker", "INVTYPE_WEAPON", 135315),
    mists_heirloom(
        42943,
        "Bloodied Arcanite Reaper",
        "INVTYPE_2HWEAPON",
        132400,
    ),
    mists_heirloom(
        42947,
        "Dignified Headmaster's Charge",
        "INVTYPE_2HWEAPON",
        133445,
    ),
];

const fn mists_heirloom(
    item_id: u32,
    name: &'static str,
    equip_loc: &'static str,
    icon: u32,
) -> HeirloomSeed {
    HeirloomSeed {
        max_level: 80,
        ..heirloom(item_id, name, equip_loc, icon, 0)
    }
}

const RETAIL_PLATE: &[(i32, u32)] = &[
    (1, 211993),  // Entombed Seraph's Casque
    (2, 230637),  // Astral Gladiator's Amulet
    (3, 211991),  // Entombed Seraph's Plumes
    (5, 211996),  // Entombed Seraph's Breastplate
    (6, 211990),  // Entombed Seraph's Waistguard
    (7, 211992),  // Entombed Seraph's Greaves
    (8, 211995),  // Entombed Seraph's Sabatons
    (9, 211989),  // Entombed Seraph's Shackles
    (10, 211994), // Entombed Seraph's Castigation
    (11, 225748), // Seal of the Silent Vigil
    (12, 215135), // Ring of Earthen Craftsmanship
    (13, 218715), // Forged Gladiator's Emblem
    (14, 236914), // Unbound Vision Journal
    (15, 211988), // Entombed Seraph's Greatcloak
];

/// The Paladin set of level 60, with items of the same raids.
const JUDGEMENT: &[(i32, u32)] = &[
    (1, 16955),  // Judgement Crown
    (2, 18404),  // Onyxia Tooth Pendant
    (3, 16953),  // Judgement Spaulders
    (5, 16958),  // Judgement Breastplate
    (6, 16952),  // Judgement Belt
    (7, 16954),  // Judgement Legplates
    (8, 16957),  // Judgement Sabatons
    (9, 16951),  // Judgement Bindings
    (10, 16956), // Judgement Gauntlets
    (11, 17063), // Band of Accuria
    (12, 18821), // Quick Strike Ring
    (13, 19406), // Drake Fang Talisman
    (14, 11815), // Hand of Justice
    (15, 19436), // Cloak of Draconic Might
];

/// Authored level-20 Paladin outfit, also the outfit of the shipped scenario.
const FOREVER_OUTFIT: &[(i32, u32)] = &[
    (4, 2575),  // Red Linen Shirt
    (5, 2866),  // Rough Bronze Cuirass
    (6, 2857),  // Runed Copper Belt
    (7, 2865),  // Rough Bronze Leggings
    (9, 2854),  // Runed Copper Bracers
    (15, 5314), // Boar Hunter's Cape
];

const RETAIL_TOYS: &[(u32, bool)] = &[
    (166779, true),
    (13379, true),
    (34480, true),
    (33927, true),
    (119210, true),
    (69227, true),
    (88589, true),
    (86575, true),
    (104324, true),
    (211946, false),
];

/// The Retail toys that Mists has.
const MISTS_TOYS: &[(u32, bool)] = &[
    (13379, true),
    (34480, true),
    (33927, true),
    (69227, true),
    (88589, true),
    (86575, true),
    (104324, false),
];

#[cfg(test)]
#[path = "client_items_tests.rs"]
mod tests;
