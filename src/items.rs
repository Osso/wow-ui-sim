//! Pinned 70707 item rows used by the Forever shipped scenario and Legacy track.

pub use sim_data::items::{ITEM_DB, ItemInfo};

#[cfg(feature = "client-retail")]
mod retail_wardrobe_icons;

pub fn icon_for_item(id: u32) -> Option<u32> {
    #[cfg(feature = "client-retail")]
    if let Some(icon) = retail_wardrobe_icons::icon(id) {
        return Some(icon);
    }
    get_item(id)
        .map(|item| item.icon_file_data_id)
        .filter(|&icon| icon != 0)
}

/// Plain Letter: Forever 70707 catalog row; Retail and Wrath copy item identity is INFERRED.
#[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
pub(crate) const PLAIN_LETTER_ID: u32 = 8383;

#[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
static PLAIN_LETTER: ItemInfo = ItemInfo {
    name: "Plain Letter",
    quality: 1,
    item_level: 1,
    required_level: 0,
    inventory_type: 0,
    sell_price: 0,
    stackable: 1,
    bonding: 1,
    expansion_id: 0,
    artifact_id: 0,
    gem_properties: 0,
    flags_0: Some(0),
    flags_1: Some(24580),
    flags_3: Some(0),
    item_class: Some(15),
    item_subclass: Some(0),
    icon_file_data_id: 134327,
    stat_percent_editor: [0; 10],
    stat_modifier_bonus_stat: [-1; 10],
    socket_types: [0; 3],
};

#[cfg(feature = "client-wowforever")]
static FOREVER_ITEMS: phf::Map<u32, ItemInfo> = phf::phf_map! {
    // Audit 63: 70707 Item rows joined by ID to the retained ItemSparse subset.
    724u32 => ItemInfo {
        name: "Goretusk Liver Pie", quality: 1, item_level: 15, required_level: 5,
        inventory_type: 0, sell_price: 25, stackable: 20, bonding: 0, expansion_id: 0,
        artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24576),
        flags_3: Some(0), item_class: Some(0), item_subclass: Some(5), icon_file_data_id: 133952,
        stat_percent_editor: [0; 10], stat_modifier_bonus_stat: [-1; 10], socket_types: [0; 3],
    },
    737u32 => ItemInfo {
        name: "Holy Spring Water", quality: 1, item_level: 1, required_level: 0,
        inventory_type: 0, sell_price: 0, stackable: 1, bonding: 1, expansion_id: 0,
        artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24576),
        flags_3: Some(0), item_class: Some(12), item_subclass: Some(0), icon_file_data_id: 134712,
        stat_percent_editor: [0; 10], stat_modifier_bonus_stat: [-1; 10], socket_types: [0; 3],
    },
    // R88h271 VERIFIED (70707 ItemSparse): name, level and bonding; remaining
    // fields UNKNOWN in 70707, held at neutral values pending a full row.
    118u32 => ItemInfo { name: "Minor Healing Potion", quality: 1, item_level: 5, required_level: 1, inventory_type: 0, sell_price: 5, stackable: 200, bonding: 0, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(8192), flags_3: Some(16384), item_class: Some(0), item_subclass: Some(1), icon_file_data_id: 134829, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    2444u32 => ItemInfo { name: "Ornate Buckler", quality: 1, item_level: 50, required_level: 0, inventory_type: 14, sell_price: 0, stackable: 1, bonding: 0, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24576), flags_3: Some(0), item_class: Some(4), item_subclass: Some(6), icon_file_data_id: 134956, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    2217u32 => ItemInfo { name: "Rectangular Shield", quality: 0, item_level: 17, required_level: 12, inventory_type: 14, sell_price: 243, stackable: 1, bonding: 0, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24576), flags_3: Some(0), item_class: Some(4), item_subclass: Some(6), icon_file_data_id: 134949, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    2575u32 => ItemInfo { name: "Red Linen Shirt", quality: 1, item_level: 10, required_level: 0, inventory_type: 4, sell_price: 25, stackable: 1, bonding: 0, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24580), flags_3: Some(0), item_class: Some(4), item_subclass: Some(0), icon_file_data_id: 135029, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    2848u32 => ItemInfo { name: "Bronze Mace", quality: 2, item_level: 22, required_level: 17, inventory_type: 13, sell_price: 898, stackable: 1, bonding: 0, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24580), flags_3: Some(0), item_class: Some(2), item_subclass: Some(4), icon_file_data_id: 133483, stat_percent_editor: [10000, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [7, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    2854u32 => ItemInfo { name: "Runed Copper Bracers", quality: 2, item_level: 19, required_level: 14, inventory_type: 9, sell_price: 225, stackable: 1, bonding: 2, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24580), flags_3: Some(32), item_class: Some(4), item_subclass: Some(3), icon_file_data_id: 132602, stat_percent_editor: [6666, 6666, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [4, 7, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    2857u32 => ItemInfo { name: "Runed Copper Belt", quality: 2, item_level: 18, required_level: 13, inventory_type: 6, sell_price: 198, stackable: 1, bonding: 2, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24580), flags_3: Some(32), item_class: Some(4), item_subclass: Some(3), icon_file_data_id: 132492, stat_percent_editor: [7601, 5066, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [4, 7, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    2865u32 => ItemInfo { name: "Rough Bronze Leggings", quality: 2, item_level: 21, required_level: 16, inventory_type: 7, sell_price: 577, stackable: 1, bonding: 2, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24580), flags_3: Some(32), item_class: Some(4), item_subclass: Some(3), icon_file_data_id: 134583, stat_percent_editor: [7143, 5714, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [7, 6, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    2866u32 => ItemInfo { name: "Rough Bronze Cuirass", quality: 2, item_level: 23, required_level: 18, inventory_type: 5, sell_price: 601, stackable: 1, bonding: 2, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24580), flags_3: Some(32), item_class: Some(4), item_subclass: Some(3), icon_file_data_id: 132630, stat_percent_editor: [10000, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [7, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    5314u32 => ItemInfo { name: "Boar Hunter's Cape", quality: 2, item_level: 20, required_level: 0, inventory_type: 16, sell_price: 528, stackable: 1, bonding: 1, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24580), flags_3: Some(32), item_class: Some(4), item_subclass: Some(1), icon_file_data_id: 133762, stat_percent_editor: [10000, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [3, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    276236u32 => ItemInfo { name: "Holstered Replica Ironforge Air Rifle", quality: 3, item_level: 1, required_level: 0, inventory_type: 0, sell_price: 0, stackable: 1, bonding: 1, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24580), flags_3: Some(0), item_class: Some(15), item_subclass: Some(4), icon_file_data_id: 135630, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    277714u32 => ItemInfo { name: "Spectral Bear Cub", quality: 3, item_level: 1, required_level: 0, inventory_type: 0, sell_price: 0, stackable: 1, bonding: 1, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(64), flags_1: Some(24580), flags_3: Some(0), item_class: Some(15), item_subclass: Some(2), icon_file_data_id: 294471, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    277717u32 => ItemInfo { name: "Spectral Bear Tabard", quality: 3, item_level: 1, required_level: 0, inventory_type: 19, sell_price: 0, stackable: 1, bonding: 1, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24580), flags_3: Some(0), item_class: Some(4), item_subclass: Some(0), icon_file_data_id: 7941423, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    277718u32 => ItemInfo { name: "Reins of the Spectral Bear", quality: 4, item_level: 1, required_level: 60, inventory_type: 0, sell_price: 0, stackable: 1, bonding: 1, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(4160), flags_1: Some(8192), flags_3: Some(0), item_class: Some(15), item_subclass: Some(5), icon_file_data_id: 3753812, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    // VERIFIED-as-exported Camelot Item/ItemSparse rows (revised R88h273
    // Q6; Item hash-matched 70707, ItemSparse subset): 5512 Minor
    // Healthstone ilvl 10; 414 Dalaran Sharp ilvl 15 (item-spell Food
    // name differs from the catalog display name). Exact tar-members and
    // hashes are recorded in the lane REPORT.
    5512u32 => ItemInfo { name: "Minor Healthstone", quality: 1, item_level: 10, required_level: 1, inventory_type: 0, sell_price: 0, stackable: 1, bonding: 0, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(2), flags_1: Some(24580), flags_3: Some(0), item_class: Some(0), item_subclass: Some(8), icon_file_data_id: 135230, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    414u32 => ItemInfo { name: "Dalaran Sharp", quality: 1, item_level: 15, required_level: 5, inventory_type: 0, sell_price: 6, stackable: 20, bonding: 0, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24576), flags_3: Some(0), item_class: Some(0), item_subclass: Some(5), icon_file_data_id: 133995, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    // VERIFIED-as-exported Camelot Item/ItemSparse rows (audit-61
    // correction; Item hash-matched 70707, ItemSparse subset):
    // names/levels/quality/icons from the exports; item spells
    // 433/435/440/441 via item_effects_wowforever rows.
    117u32 => ItemInfo { name: "Tough Jerky", quality: 1, item_level: 5, required_level: 1, inventory_type: 0, sell_price: 1, stackable: 20, bonding: 0, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24576), flags_3: Some(0), item_class: Some(0), item_subclass: Some(5), icon_file_data_id: 133972, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    422u32 => ItemInfo { name: "Dwarven Mild", quality: 1, item_level: 25, required_level: 15, inventory_type: 0, sell_price: 25, stackable: 20, bonding: 0, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24576), flags_3: Some(0), item_class: Some(0), item_subclass: Some(5), icon_file_data_id: 133949, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    858u32 => ItemInfo { name: "Lesser Healing Potion", quality: 1, item_level: 13, required_level: 3, inventory_type: 0, sell_price: 25, stackable: 5, bonding: 0, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24576), flags_3: Some(0), item_class: Some(0), item_subclass: Some(1), icon_file_data_id: 134830, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
    929u32 => ItemInfo { name: "Healing Potion", quality: 1, item_level: 22, required_level: 12, inventory_type: 0, sell_price: 75, stackable: 5, bonding: 0, expansion_id: 0, artifact_id: 0, gem_properties: 0, flags_0: Some(0), flags_1: Some(24576), flags_3: Some(0), item_class: Some(0), item_subclass: Some(1), icon_file_data_id: 134831, stat_percent_editor: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], stat_modifier_bonus_stat: [-1, -1, -1, -1, -1, -1, -1, -1, -1, -1], socket_types: [0, 0, 0] },
};

/// IDs from every layer of the same catalog used by `get_item`.
pub(crate) fn catalog_ids() -> impl Iterator<Item = u32> {
    let ids = ITEM_DB
        .keys()
        .copied()
        .chain(sim_data::profession_item_overrides::item_ids());
    #[cfg(feature = "client-wowforever")]
    let ids = ids.chain(FOREVER_ITEMS.keys().copied());
    #[cfg(any(
        feature = "client-retail",
        feature = "client-wowforever",
        feature = "client-wrath"
    ))]
    let ids = ids.chain(std::iter::once(PLAIN_LETTER_ID));
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    let ids = ids.chain(crate::c_api::classic_professions::catalog::item_ids());
    ids
}

pub fn get_item(id: u32) -> Option<&'static ItemInfo> {
    #[cfg(any(
        feature = "client-retail",
        feature = "client-wowforever",
        feature = "client-wrath"
    ))]
    if id == PLAIN_LETTER_ID {
        return Some(&PLAIN_LETTER);
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(row) = FOREVER_ITEMS.get(&id) {
        return Some(row);
    }
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    if let Some(item) = crate::c_api::classic_professions::catalog::item(id) {
        return Some(&item.info);
    }
    sim_data::items::get_item(id)
}
