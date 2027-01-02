//! Default data for WorldState and PlayerState collections.
//!
//! Separated from state_types.rs to keep type definitions concise.

use super::state_types::*;
use std::collections::HashMap;

#[cfg(not(feature = "client-wowforever"))]
mod authored_looks;
pub(super) mod class_outfits;
mod client_items;
pub(super) use client_items::CLIENT_ITEMS;
mod forever_seeds;
pub(super) use forever_seeds::titles as forever_titles;

/// The items of the default Paladin.
pub(super) fn default_outfit() -> HashMap<i32, u32> {
    let worn = CLIENT_ITEMS.armor.iter().chain(CLIENT_ITEMS.hands);
    worn.copied().collect()
}

pub(super) fn default_equipped_items() -> HashMap<i32, EquippedItem> {
    let worn = default_outfit().into_iter();
    worn.map(|(slot, id)| (slot, EquippedItem::new(id)))
        .collect()
}

pub(super) fn default_bag_info() -> HashMap<i32, sim_inventory::BagInfo> {
    let mut bags = sim_inventory::BagInfo::default_bags();
    if let Some(layout) = crate::lua_api::state::classic_bag_layout::layout() {
        shape_classic_bags(&mut bags, layout);
    }
    if is_forever() {
        // The first bank tab is the bank without bags. INFERRED: the 24 slots of Vanilla.
        let mut bank = bags[&5].clone();
        bank.num_slots = 24;
        // The copied slot is the one of the reagent bag.
        bank.inventory_slot = None;
        bags.insert(6, bank);
    }
    seed_carried_bags(&mut bags, CLIENT_ITEMS.carried_bags);
    bags
}

fn seed_carried_bags(bags: &mut HashMap<i32, sim_inventory::BagInfo>, item_ids: [u32; 4]) {
    let e = |item_id| {
        (
            item_id,
            crate::items::get_item(item_id).expect("seeded bag item must exist"),
        )
    };
    for (index, (item_id, item)) in item_ids.map(e).into_iter().enumerate() {
        let bag = bags.get_mut(&(index as i32 + 1)).expect("seeded bag slot");
        bag.name = Some(item.name.to_owned());
        bag.item_id = Some(item_id);
    }
}

/// Replace the modern reagent bag with the classic bank, bank bags and keyring.
fn shape_classic_bags(
    bags: &mut HashMap<i32, sim_inventory::BagInfo>,
    layout: &crate::lua_api::state::classic_bag_layout::ClassicBagLayout,
) {
    use crate::lua_api::state::classic_bag_layout as classic;
    let empty = bags[&classic::FIRST_BANK_BAG].clone();
    let mut set = |bag: i32, num_slots: i32, inventory_slot: Option<i32>| {
        let mut info = empty.clone();
        (info.num_slots, info.inventory_slot) = (num_slots, inventory_slot);
        bags.insert(bag, info);
    };
    set(classic::BANK_CONTAINER, layout.bank_slots, None);
    set(classic::BANK_BAG_CONTAINER, layout.bank_bag_slots, None);
    set(classic::KEYRING_CONTAINER, classic::KEYRING_SLOTS, None);
    for index in 1..=layout.bank_bag_slots {
        let bag = classic::FIRST_BANK_BAG + index - 1;
        set(bag, 0, Some(layout.bank_bag_inventory_slot(index)));
    }
}

fn is_forever() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    ACTIVE == ClientProfile::WowForever
}

struct MountSeed {
    mount_id: u32,
    name: &'static str,
    spell_id: u32,
    icon: u32,
    mount_type: u32,
    filter_type: i32,
    source_type: i32,
    source_text: &'static str,
    collected: bool,
}

// Retail 12.1.5.70688 Mount.csv joined to SpellMisc.csv (DifficultyID = 0).
// Exact source subset and hashes: data/blizzard/db2/retail-12.1.5.70688/mount-display-provenance.json.
const MOUNT_SEEDS: &[MountSeed] = &[
    MountSeed {
        mount_id: 6,
        name: "Brown Horse",
        spell_id: 458,
        icon: 132261,
        mount_type: 230,
        filter_type: 1,
        source_type: 2,
        source_text: r#"|cFFFFD200Vendor: |rUnger Statforth|n|cFFFFD200Zone: |rWetlands|n|cFFFFD200Cost: |r1|TINTERFACE\MONEYFRAME\UI-GOLDICON.BLP:0|t"#,
        collected: true,
    },
    MountSeed {
        mount_id: 91,
        name: "Swift Palomino",
        spell_id: 23227,
        icon: 132261,
        mount_type: 230,
        filter_type: 1,
        source_type: 2,
        source_text: r#"|cFFFFD200Vendor: |rKatie Stokx|n|cFFFFD200Zone: |rStormwind City|n|cFFFFD200Cost: |r10|TINTERFACE\MONEYFRAME\UI-GOLDICON.BLP:0|t"#,
        collected: true,
    },
    MountSeed {
        mount_id: 107,
        name: "Swift Stormsaber",
        spell_id: 23338,
        icon: 132225,
        mount_type: 230,
        filter_type: 1,
        source_type: 2,
        source_text: r#"|cFFFFD200Vendor: |rLelanai|n|cFFFFD200Zone: |rDarnassus|n|cFFFFD200Cost: |r10|TINTERFACE\MONEYFRAME\UI-GOLDICON.BLP:0|t"#,
        collected: true,
    },
    MountSeed {
        mount_id: 183,
        name: "Ashes of Al'ar",
        spell_id: 40192,
        icon: 134468,
        mount_type: 424,
        filter_type: 2,
        source_type: 0,
        source_text: r#"|cFFFFD200Drop: |rKael'thas Sunstrider|n|cFFFFD200Location: |rThe Eye, Tempest Keep"#,
        collected: true,
    },
    MountSeed {
        mount_id: 363,
        name: "Invincible",
        spell_id: 72286,
        icon: 345787,
        mount_type: 424,
        filter_type: 2,
        source_type: 0,
        source_text: r#"|cFFFFD200Drop: |rThe Lich King|n|cFFFFD200Zone: |rIcecrown Citadel"#,
        collected: true,
    },
    MountSeed {
        mount_id: 280,
        name: "Traveler's Tundra Mammoth",
        spell_id: 61425,
        icon: 236240,
        mount_type: 230,
        filter_type: 1,
        source_type: 2,
        source_text: r#"|cFFFFD200Vendor: |rMei Francis|n|cFFFFD200Zone: |rCrystalsong Forest|n|cFFFFD200Cost: |r20000|TINTERFACE\MONEYFRAME\UI-GOLDICON.BLP:0|t"#,
        collected: true,
    },
    MountSeed {
        mount_id: 407,
        name: "Sandstone Drake",
        spell_id: 93326,
        icon: 461140,
        mount_type: 424,
        filter_type: 2,
        source_type: 3,
        source_text: r#"|cFFFFD200Profession: |rAlchemy"#,
        collected: true,
    },
    MountSeed {
        mount_id: 460,
        name: "Grand Expedition Yak",
        spell_id: 122708,
        icon: 616692,
        mount_type: 230,
        filter_type: 1,
        source_type: 2,
        source_text: r#"|cFFFFD200Vendor: |rUncle Bigpocket|n|cFFFFD200Zone: |rKun-Lai Summit|n|cFFFFD200Cost: |r120000|TINTERFACE\MONEYFRAME\UI-GOLDICON.BLP:0|t"#,
        collected: true,
    },
    MountSeed {
        mount_id: 656,
        name: "Llothien Prowler",
        spell_id: 171850,
        icon: 1338908,
        mount_type: 230,
        filter_type: 1,
        source_type: 1,
        source_text: r#"|cFFFFD200Quest:|r Volpin the Elusive|n|cFFFFD200Zone:|r Suramar|n"#,
        collected: true,
    },
    MountSeed {
        mount_id: 1039,
        name: "Mighty Caravan Brutosaur",
        spell_id: 264058,
        icon: 1881827,
        mount_type: 230,
        filter_type: 1,
        source_type: 2,
        source_text: r#"|cFFFFD200Vendor: |rTalutu|n|cFFFFD200Zone: |rZuldazar|n|cFFFFD200Cost: |r5000000|TINTERFACE\MONEYFRAME\UI-GOLDICON.BLP:0|t|n|n|cFFFFD200Vendor: |rTricky Nick|n|cFFFFD200Zone: |rTiragarde Sound|n|cFFFFD200Cost: |r5000000|TINTERFACE\MONEYFRAME\UI-GOLDICON.BLP:0|t"#,
        collected: false,
    },
];

/// (mount ID of a seed, the mount for a client without the spell of the seed). The types are those
/// of the `Mount` table of Wrath and Mists, which have no source text; the source type is a scenario value.
static OLDER_MOUNTS: [(u32, MountSeed); 4] = [
    (
        407,
        older_mount((246, 59567, 236230), "Azure Drake", 248, true),
    ),
    (
        460,
        older_mount((237, 54753, 236245), "White Polar Bear", 230, true),
    ),
    (
        656,
        older_mount((185, 41252, 132372), "Raven Lord", 230, true),
    ),
    (
        1039,
        older_mount((265, 60002, 236233), "Time-Lost Proto-Drake", 248, false),
    ),
];

const fn older_mount(
    (mount_id, spell_id, icon): (u32, u32, u32),
    name: &'static str,
    mount_type: u32,
    collected: bool,
) -> MountSeed {
    MountSeed {
        mount_id,
        name,
        spell_id,
        icon,
        mount_type,
        filter_type: if mount_type == 248 { 2 } else { 1 },
        source_type: 0,
        source_text: "",
        collected,
    }
}

fn client_mount(seed: &'static MountSeed) -> &'static MountSeed {
    if crate::spell_lookup::spell_exists(seed.spell_id) {
        return seed;
    }
    let older = OLDER_MOUNTS.iter().find(|(id, _)| *id == seed.mount_id);
    &older.expect("a mount for the older clients").1
}

/// The flying mounts of the seeds have the type 424 on Retail and PTR, and 248 in the older tables.
fn client_mount_type(mount_type: u32) -> u32 {
    match mount_type {
        424 if cfg!(feature = "client-mists") => 248,
        other => other,
    }
}

/// INFERRED from the sellers of these mounts: the kept table rows have no faction column.
fn seed_mount_faction(mount_id: u32) -> Option<&'static str> {
    match mount_id {
        6 | 9 | 11 | 18 | 21 | 91 | 107 | 280 => Some("Alliance"),
        71 => Some("Horde"),
        _ => None,
    }
}

pub(super) fn default_mounts() -> Vec<MountData> {
    if cfg!(any(feature = "client-wowforever", vanilla_client_api)) {
        return forever_seeds::mounts();
    }
    MOUNT_SEEDS
        .iter()
        .map(client_mount)
        .map(|seed| MountData {
            mount_id: seed.mount_id,
            name: seed.name.to_owned(),
            spell_id: seed.spell_id,
            icon: seed.icon,
            is_collected: seed.collected,
            is_usable: seed.collected,
            mount_type: client_mount_type(seed.mount_type),
            filter_type: seed.filter_type,
            source_type: seed.source_type,
            source_text: seed.source_text.to_owned(),
            lore_text: String::new(),
            link_selection: None,
            faction: seed_mount_faction(seed.mount_id),
            player_condition: None,
        })
        .collect()
}

// VERIFIED (70688 R88h244 / mount-journal-links handoff): these are retained
// base rows, not a live player's appearance. The zero mask is demo policy.
pub(super) fn seed_retail_mount_displays(world: &mut WorldState) {
    let displays =
        include_str!("../../../../data/blizzard/db2/retail-12.1.5.70688/MountLinkDisplays.tsv");
    for (mount_id, display_id) in mount_link_data_pairs(displays) {
        world
            .mount_display_rows
            .entry(mount_id)
            .or_default()
            .push(MountDisplayRow {
                display_id,
                condition_id: None,
            });
    }
    let counts =
        include_str!("../../../../data/blizzard/db2/retail-12.1.5.70688/MountLinkModelCounts.tsv");
    world.retail_mount_link.model_match_counts.extend(
        mount_link_data_pairs(counts).map(|(display_id, count)| (display_id, count as usize)),
    );
}

// INFERRED for 70707: use the user-approved, readable 71139 association
// rows as demo selections. The encrypted rows and native selection order are unknown.
pub(super) fn seed_forever_mount_links(world: &mut WorldState) {
    let rows =
        include_str!("../../../../data/blizzard/db2/wowforever-1.60.1.71139/MountLinkDisplays.tsv");
    for row in rows.lines().skip(1) {
        let columns: Vec<u32> = row
            .split('\t')
            .map(|value| value.parse().expect("Forever mount link data value"))
            .collect();
        let [mount_id, spell_id, _, display_id, condition_id] = columns[..] else {
            panic!("Forever mount link data columns");
        };
        assert_eq!(condition_id, 0, "demo mount display must be unconditional");
        let mount = world
            .mounts
            .iter_mut()
            .find(|mount| mount.mount_id == mount_id && mount.spell_id == spell_id)
            .expect("Forever mount link data must match a demo mount");
        mount.link_selection = Some(MountLinkSelection {
            creature_display_id: display_id,
            ..Default::default()
        });
    }
}

fn mount_link_data_pairs(rows: &str) -> impl Iterator<Item = (u32, u32)> + '_ {
    rows.lines().skip(1).map(|row| {
        let (key, value) = row.split_once('\t').expect("mount link data columns");
        (
            key.parse().expect("mount link data key"),
            value.parse().expect("mount link data value"),
        )
    })
}

type PetSeed = (u32, &'static str, u32, i32, i32, i32, bool);

pub(super) fn default_pets() -> Vec<PetData> {
    if is_forever() {
        return forever_seeds::pets();
    }
    let rows: [PetSeed; 10] = [
        (39, "Mechanical Squirrel", 132932, 9, 25, 3, true),
        (87, "Phoenix Hatchling", 132837, 6, 25, 3, true),
        (68, "Cat", 132576, 7, 1, 1, true),
        (254, "Lil' Ragnaros", 134153, 6, 25, 4, true),
        (1266, "Xu-Fu, Cub of Xuen", 648459, 7, 25, 4, true),
        (630, "Clockwork Gnome", 425954, 9, 25, 3, true),
        (846, "Anubisath Idol", 607552, 0, 25, 3, true),
        (40, "Bombay Cat", 132576, 7, 1, 1, true),
        (1395, "Iron Starlette", 971374, 9, 25, 3, true),
        (2403, "Pocopoc", 4038816, 9, 25, 4, false),
    ];
    rows.into_iter().enumerate().map(pet_from_seed).collect()
}

fn pet_from_seed((index, seed): (usize, PetSeed)) -> PetData {
    let (species, name, icon, pet_type, level, quality, collected) = seed;
    let (species_id, icon, pet_type) = retail_pet_identity(species, icon, pet_type);
    let name = companion_species_name(species_id, name);
    PetData {
        pet_id: format!("BattlePet-0-{:08X}", index + 1),
        species_id,
        name: name.to_string(),
        icon,
        pet_type,
        source_index: None,
        level,
        quality,
        is_collected: collected,
        custom_name: None,
        is_favorite: false,
        release_allowed: false,
        journal_species_flags: None,
        journal_owned_flags: None,
        can_attach_to_decor: false,
        creature_model_scale: Some(1.0),
    }
}

fn companion_species_name(species: u32, scenario_name: &'static str) -> &'static str {
    use crate::client_profile::{ACTIVE, ClientProfile};
    match ACTIVE {
        // R88h226/R88h230: Retail species 87 is Sprite Darter, not Phoenix (175).
        ClientProfile::Retail if species == 87 => "Sprite Darter Hatchling",
        _ => scenario_name,
    }
}

fn forever_companion_name(species: u32) -> Option<&'static str> {
    const ROWS: &str = include_str!(
        "../../../../data/blizzard/db2/wowforever-1.60.1.71619/CompanionSpeciesNames.tsv"
    );
    ROWS.lines().skip(2).find_map(|row| {
        let mut fields = row.splitn(3, '\t');
        let id = fields.next()?.parse::<u32>().ok()?;
        if id != species {
            return None;
        }
        fields.nth(1)
    })
}

// Retail 70783 BattlePetSpecies joined to SpellName by SummonSpellID.
fn retail_pet_identity(species: u32, icon: u32, pet_type: i32) -> (u32, u32, i32) {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Retail {
        return (species, icon, pet_type);
    }
    match species {
        1266 => (1266, 877410, 7),  // Xu-Fu, spell 145696
        1395 => (1387, 892829, 9),  // Iron Starlette, spell 155838
        2403 => (3247, 4327611, 5), // Pocopoc, spell 367376
        _ => (species, icon, pet_type),
    }
}

pub(super) fn default_toys() -> Vec<ToyData> {
    let toy = |&(item_id, collected): &(u32, bool)| {
        let item = crate::items::get_item(item_id).expect("seeded toy item must exist");
        toy_data(item_id, item, collected)
    };
    CLIENT_ITEMS.toys.iter().map(toy).collect()
}

pub fn toy_data(item_id: u32, item: &crate::items::ItemInfo, collected: bool) -> ToyData {
    ToyData {
        item_id,
        name: item.name.to_string(),
        icon: item.icon_file_data_id,
        is_collected: collected,
        is_usable: collected,
    }
}

struct WarbandSceneSeed {
    id: u32,
    name: &'static str,
    description: &'static str,
    source: &'static str,
    quality: i32,
    texture_kit: &'static str,
    is_collected: bool,
    is_favorite: bool,
    has_fanfare: bool,
    source_type: i32,
}

const DEFAULT_WARBAND_SCENES: [WarbandSceneSeed; 4] = [
    WarbandSceneSeed {
        id: 1,
        name: "Harbor Camp",
        description: "A windswept camp overlooking the harbor.",
        source: "Rewarded from the opening Warband questline.",
        quality: 2,
        texture_kit: "campcollection-bg-image1",
        is_collected: true,
        is_favorite: true,
        has_fanfare: false,
        source_type: 1,
    },
    WarbandSceneSeed {
        id: 2,
        name: "Evergreen Grove",
        description: "A quiet glade with druidic furnishings.",
        source: "Purchased from the Trading Post.",
        quality: 3,
        texture_kit: "campcollection-bg-image2",
        is_collected: true,
        is_favorite: false,
        has_fanfare: false,
        source_type: 2,
    },
    WarbandSceneSeed {
        id: 3,
        name: "Storm Camp",
        description: "A fortified site built for foul weather.",
        source: "Complete a seasonal event to unlock.",
        quality: 3,
        texture_kit: "campcollection-bg-image3",
        is_collected: false,
        is_favorite: false,
        has_fanfare: false,
        source_type: 3,
    },
    WarbandSceneSeed {
        id: 4,
        name: "Dragonflight Perch",
        description: "A high cliffside camp with dragonriding access.",
        source: "Earned from a meta achievement.",
        quality: 4,
        texture_kit: "campcollection-bg-image4",
        is_collected: false,
        is_favorite: false,
        has_fanfare: false,
        source_type: 4,
    },
];

pub(super) fn default_warband_scenes() -> Vec<WarbandSceneData> {
    let seeds = CLIENT_ITEMS.warband_scenes.iter();
    seeds.map(warband_scene_from_seed).collect()
}

fn warband_scene_from_seed(seed: &WarbandSceneSeed) -> WarbandSceneData {
    WarbandSceneData {
        warband_scene_id: seed.id,
        name: seed.name.to_string(),
        description: seed.description.to_string(),
        source: seed.source.to_string(),
        quality: seed.quality,
        texture_kit: seed.texture_kit.to_string(),
        is_collected: seed.is_collected,
        is_favorite: seed.is_favorite,
        has_fanfare: seed.has_fanfare,
        source_type: seed.source_type,
    }
}

/// The wardrobe at the start. WoW Forever has real looks of its build only. The other
/// clients have authored armor and weapon rows; Retail and PTR add real weapon looks.
///
/// Category IDs from Enum.TransmogCollectionType:
///   Head=1, Shoulder=2, Back=3, Chest=4, Shirt=5, Tabard=6, Wrist=7,
///   Hands=8, Waist=9, Legs=10, Feet=11, OneHSword=14, Staff=23, Shield=18
#[cfg(not(feature = "client-wowforever"))]
pub(super) fn default_transmog_appearances() -> Vec<TransmogAppearance> {
    let authored = authored_looks::appearances();
    #[cfg(modern_retail_api)]
    let authored = authored.chain(catalog_appearances());
    authored.collect()
}

#[cfg(feature = "client-wowforever")]
pub(super) fn default_transmog_appearances() -> Vec<TransmogAppearance> {
    catalog_appearances().collect()
}

/// Authored membership: four of five looks of each type are collected, as in
/// the authored rows.
#[cfg(modern_retail_api)]
fn catalog_appearances() -> impl Iterator<Item = TransmogAppearance> {
    let mut looks_of_type = std::collections::HashMap::<i32, usize>::new();
    sim_data_profile::wardrobe::SOURCES
        .iter()
        .map(move |source| {
            let look = looks_of_type.entry(source.category).or_default();
            *look += 1;
            TransmogAppearance {
                source_id: source.id,
                visual_id: source.visual,
                category_id: source.category,
                item_id: source.item,
                is_collected: !look.is_multiple_of(5),
                source_type: source.source_type,
                item_mod_id: source.modifier,
                inventory_type: Some(source.inventory_type),
            }
        })
}

pub(super) fn default_heirlooms() -> Vec<HeirloomData> {
    let seeds = CLIENT_ITEMS.heirlooms.iter();
    seeds.map(heirloom_from_seed).collect()
}

struct HeirloomSeed {
    item_id: u32,
    name: &'static str,
    equip_loc: &'static str,
    icon: u32,
    upgrade_level: i32,
    source: &'static str,
    min_level: i32,
    max_level: i32,
}

// Item, ItemSparse and Heirloom DB2, Retail 12.1.5.70688: current ItemID,
// Display_lang, InventoryType and IconFileDataID (not static/legacy IDs).
const DEFAULT_HEIRLOOMS: [HeirloomSeed; 11] = [
    heirloom(122245, "Polished Helm of Valor", "INVTYPE_HEAD", 133070, 6),
    heirloom(
        122381,
        "Polished Breastplate of Valor",
        "INVTYPE_CHEST",
        132738,
        6,
    ),
    heirloom(
        122355,
        "Polished Spaulders of Valor",
        "INVTYPE_SHOULDER",
        135061,
        6,
    ),
    heirloom(
        122359,
        "Preened Ironfeather Shoulders",
        "INVTYPE_SHOULDER",
        135037,
        6,
    ),
    heirloom(122384, "Tattered Dreadmist Robe", "INVTYPE_ROBE", 132690, 6),
    heirloom(
        122264,
        "Burnished Legplates of Might",
        "INVTYPE_LEGS",
        134584,
        6,
    ),
    heirloom(
        122253,
        "Mystical Kilt of Elements",
        "INVTYPE_LEGS",
        134583,
        6,
    ),
    heirloom(122350, "Balanced Heartseeker", "INVTYPE_WEAPON", 135315, 6),
    heirloom(
        122349,
        "Bloodied Arcanite Reaper",
        "INVTYPE_2HWEAPON",
        132400,
        6,
    ),
    heirloom(
        122353,
        "Dignified Headmaster's Charge",
        "INVTYPE_2HWEAPON",
        133445,
        6,
    ),
    heirloom(
        122663,
        "Eternal Amulet of the Redeemed",
        "INVTYPE_NECK",
        133295,
        0,
    ),
];

const fn heirloom(
    item_id: u32,
    name: &'static str,
    equip_loc: &'static str,
    icon: u32,
    upgrade_level: i32,
) -> HeirloomSeed {
    HeirloomSeed {
        item_id,
        name,
        equip_loc,
        icon,
        upgrade_level,
        source: "Vendor",
        min_level: 1,
        max_level: 50,
    }
}

fn heirloom_from_seed(seed: &HeirloomSeed) -> HeirloomData {
    HeirloomData {
        item_id: seed.item_id,
        name: seed.name.into(),
        equip_loc: seed.equip_loc.into(),
        icon: seed.icon,
        upgrade_level: seed.upgrade_level,
        source: seed.source.into(),
        min_level: seed.min_level,
        max_level: seed.max_level,
    }
}

pub(super) fn default_premade_listings() -> Vec<PremadeListing> {
    let client = crate::client_profile::ACTIVE;
    let seeds =
        if client.has_vanilla_world() || client == crate::client_profile::ClientProfile::Wrath {
            &VANILLA_PREMADE_LISTINGS
        } else if client == crate::client_profile::ClientProfile::Mists {
            &MISTS_PREMADE_LISTINGS
        } else {
            &RETAIL_PREMADE_LISTINGS
        };
    seeds
        .iter()
        .enumerate()
        .map(premade_listing_from_seed)
        .collect()
}

/// `Enum.LFGEntryGeneralPlaystyle` codes as named constants; raw numbers are
/// otherwise opaque in the seed table.
const PLAYSTYLE_LEARNING: i32 = 1;
const PLAYSTYLE_FUN_RELAXED: i32 = 2;
const PLAYSTYLE_FUN_SERIOUS: i32 = 3;

/// Faction id encoding for `leaderFactionGroup` (`PLAYER_FACTION_GROUP`):
/// 0 = Horde, 1 = Alliance.
const FACTION_HORDE: i32 = 0;
const FACTION_ALLIANCE: i32 = 1;

struct PremadeListingSeed {
    name: &'static str,
    comment: &'static str,
    leader_name: &'static str,
    activity_id: u32,
    tanks: i32,
    healers: i32,
    damagers: i32,
    max_members: i32,
    general_playstyle: i32,
    leader_faction_group: i32,
}

// INFERRED authored groups; the activity IDs are in defaults/lfg/retail.rs.
#[rustfmt::skip]
const RETAIL_PREMADE_LISTINGS: [PremadeListingSeed; 8] = [
    premade_listing("+15 Ruby chill run", "Know mechanics, 2.5k io", "Thrallx", 1176, 1, 1, 1, 5, PLAYSTYLE_FUN_SERIOUS, FACTION_HORDE),
    premade_listing("+12 Altar weekly", "Weekly key, all welcome", "Jainavx", 1933, 0, 1, 1, 5, PLAYSTYLE_FUN_RELAXED, FACTION_ALLIANCE),
    premade_listing("Venomous Abyss HC fresh", "AOTC prog, be geared", "Anduin", 1956, 2, 3, 7, 30, PLAYSTYLE_FUN_SERIOUS, FACTION_ALLIANCE),
    premade_listing("Venomous Abyss N learn", "Learning run, patient", "Sylvanas", 1955, 2, 2, 4, 30, PLAYSTYLE_LEARNING, FACTION_HORDE),
    premade_listing("World bosses weekly", "Quick kill, summon up", "Khadgar", 1735, 3, 4, 11, 40, PLAYSTYLE_FUN_RELAXED, FACTION_ALLIANCE),
    premade_listing("2v2 Arena chill", "Just capping", "Garrosh", 6, 0, 0, 1, 2, PLAYSTYLE_FUN_RELAXED, FACTION_HORDE),
    premade_listing("RBG yolo", "Casual RBG, no rage", "Velen", 19, 1, 2, 4, 10, PLAYSTYLE_FUN_RELAXED, FACTION_ALLIANCE),
    premade_listing("WQ group Harandar", "Doing WQs together", "Malfurion", 1753, 0, 0, 3, 5, PLAYSTYLE_FUN_RELAXED, FACTION_ALLIANCE),
];

// INFERRED authored groups; the activity IDs are in defaults/lfg/{era,forever,wrath}.rs.
#[rustfmt::skip]
const VANILLA_PREMADE_LISTINGS: [PremadeListingSeed; 8] = [
    premade_listing("Deadmines chill run", "Looking for two more", "Thrallx", 799, 1, 1, 1, 5, PLAYSTYLE_FUN_SERIOUS, FACTION_ALLIANCE),
    premade_listing("Wailing Caverns run", "All welcome", "Jainavx", 796, 0, 1, 1, 5, PLAYSTYLE_FUN_RELAXED, FACTION_ALLIANCE),
    premade_listing("Molten Core fresh", "Bring supplies", "Anduin", 839, 2, 3, 7, 40, PLAYSTYLE_FUN_SERIOUS, FACTION_ALLIANCE),
    premade_listing("Zul'Gurub learn", "Learning run, patient", "Sylvanas", 836, 2, 2, 4, 20, PLAYSTYLE_LEARNING, FACTION_HORDE),
    premade_listing("Westfall quests", "Finish the local quests", "Khadgar", 854, 0, 0, 2, 4, PLAYSTYLE_FUN_RELAXED, FACTION_ALLIANCE),
    premade_listing("Warsong Gulch", "Level 20–29", "Garrosh", 920, 0, 0, 1, 10, PLAYSTYLE_FUN_RELAXED, FACTION_HORDE),
    premade_listing("Arathi Basin", "Casual battleground", "Velen", 926, 1, 2, 4, 15, PLAYSTYLE_FUN_RELAXED, FACTION_ALLIANCE),
    premade_listing("Duskwood quests", "Questing together", "Malfurion", 855, 0, 0, 3, 4, PLAYSTYLE_FUN_RELAXED, FACTION_ALLIANCE),
];

// INFERRED authored groups; the activity IDs are in defaults/lfg/mists.rs.
#[rustfmt::skip]
const MISTS_PREMADE_LISTINGS: [PremadeListingSeed; 8] = [
    premade_listing("Jade Serpent chill run", "Looking for two more", "Thrallx", 163, 1, 1, 1, 5, PLAYSTYLE_FUN_SERIOUS, FACTION_ALLIANCE),
    premade_listing("Scholomance heroic", "All welcome", "Jainavx", 168, 0, 1, 1, 5, PLAYSTYLE_FUN_RELAXED, FACTION_ALLIANCE),
    premade_listing("Mogu'shan Vaults 25 fresh", "Know the first bosses", "Anduin", 337, 2, 3, 7, 25, PLAYSTYLE_FUN_SERIOUS, FACTION_ALLIANCE),
    premade_listing("Heart of Fear 10 learn", "Learning run, patient", "Sylvanas", 339, 1, 2, 4, 10, PLAYSTYLE_LEARNING, FACTION_HORDE),
    premade_listing("Icecrown quests", "Finish the local quests", "Khadgar", 1119, 0, 0, 2, 5, PLAYSTYLE_FUN_RELAXED, FACTION_ALLIANCE),
    premade_listing("2v2 Arena chill", "Just capping", "Garrosh", 1797, 0, 0, 1, 2, PLAYSTYLE_FUN_RELAXED, FACTION_HORDE),
    premade_listing("RBG yolo", "Casual RBG, no rage", "Velen", 1926, 1, 2, 4, 10, PLAYSTYLE_FUN_RELAXED, FACTION_ALLIANCE),
    premade_listing("Storm Peaks quests", "Questing together", "Malfurion", 1115, 0, 0, 3, 5, PLAYSTYLE_FUN_RELAXED, FACTION_ALLIANCE),
];

const fn premade_listing(
    name: &'static str,
    comment: &'static str,
    leader_name: &'static str,
    activity_id: u32,
    tanks: i32,
    healers: i32,
    damagers: i32,
    max_members: i32,
    general_playstyle: i32,
    leader_faction_group: i32,
) -> PremadeListingSeed {
    PremadeListingSeed {
        name,
        comment,
        leader_name,
        activity_id,
        tanks,
        healers,
        damagers,
        max_members,
        general_playstyle,
        leader_faction_group,
    }
}

fn premade_listing_from_seed((index, seed): (usize, &PremadeListingSeed)) -> PremadeListing {
    let search_result_id = index as u32 + 1;
    let mut listing = PremadeListing {
        metadata: Default::default(),
        search_result_id,
        name: seed.name.to_string(),
        comment: seed.comment.to_string(),
        leader_name: seed.leader_name.to_string(),
        activity_id: seed.activity_id,
        max_members: seed.max_members,
        voice_chat: String::new(),
        auto_accept: false,
        is_delisted: false,
        party_guid: format!("Party-3-0000-1234-{search_result_id:08X}"),
        general_playstyle: seed.general_playstyle,
        cross_faction_listing: false,
        leader_faction_group: seed.leader_faction_group,
        members: Vec::new(),
    };
    for (role, count) in [
        ("TANK", seed.tanks),
        ("HEALER", seed.healers),
        ("DAMAGER", seed.damagers),
    ] {
        for _ in 0..count {
            listing.add_example_member(role);
        }
    }
    listing
}
