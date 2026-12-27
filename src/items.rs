//! Item rows of the active client. Its table decides which items exist and gives their values;
//! the detailed rows add only the fields that the table lacks.
//! See `docs/specs/client-item-tables.md`.

pub use sim_data::items::{ITEM_DB, ItemInfo};
#[cfg(any(
    feature = "profile-retail",
    feature = "client-mists",
    feature = "client-wrath"
))]
use sim_data_profile::item_socket_table::socket_types;
use sim_data_profile::item_table::{ItemRow, client_table};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// Plain Letter: Forever 70707 catalog row; Retail and Wrath copy item identity is INFERRED.
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
pub(crate) const PLAIN_LETTER_ID: u32 = 8383;

#[cfg(any(
    feature = "retail-12-1-5",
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

/// IDs of the detailed rows only. An ID can have no row on this client.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn catalog_ids() -> impl Iterator<Item = u32> {
    let ids = ITEM_DB
        .keys()
        .copied()
        .chain(sim_data::profession_item_overrides::item_ids());
    #[cfg(feature = "client-wowforever")]
    let ids = ids.chain(FOREVER_ITEMS.keys().copied());
    ids.chain(std::iter::once(PLAIN_LETTER_ID))
}

/// The item set of an item, 0 without one.
pub(crate) fn item_set(id: u32) -> u32 {
    let row = client_table().row(id);
    row.map_or(0, |row| u32::from(row.item_set))
}

/// The listed row only. Readers with a `SimState` use `SimState::item_info`.
///
/// An ID without a row in the table does not exist on this client.
///
/// Callers keep `'static` rows. The process keeps one row per item ID that it read, so the
/// number of items in the table limits the memory.
pub fn get_item(id: u32) -> Option<&'static ItemInfo> {
    static ROWS: LazyLock<Mutex<HashMap<u32, &'static ItemInfo>>> = LazyLock::new(Mutex::default);
    let mut rows = ROWS.lock().expect("no reader of the item rows panics");
    if let Some(item) = rows.get(&id) {
        return Some(*item);
    }
    let row = client_table().row(id)?;
    let item: &'static ItemInfo = Box::leak(Box::new(item_from_row(id, row)));
    rows.insert(id, item);
    Some(item)
}

/// Item rows that the host supplied.
#[derive(Default)]
pub struct ItemOverrides(HashMap<u32, &'static ItemInfo>);

impl ItemOverrides {
    /// Readers keep `'static` rows, as from `get_item`: a supplied row stays in memory.
    /// Without a class of its own, the item keeps the listed class.
    pub fn insert(&mut self, id: u32, mut item: ItemInfo) {
        if let (None, Some(listed)) = (item.item_class, item_kind(id)) {
            item.item_class = Some(listed.class);
            item.item_subclass = Some(listed.subclass);
        }
        self.0.insert(id, Box::leak(Box::new(item)));
    }

    pub fn remove(&mut self, id: &u32) {
        self.0.remove(id);
    }

    pub(crate) fn get(&self, id: u32) -> Option<&'static ItemInfo> {
        self.0.get(&id).copied()
    }

    /// The one item lookup: a row that the host supplied, else the row of the client.
    pub(crate) fn item_info(&self, id: u32) -> Option<&'static ItemInfo> {
        self.get(id).or_else(|| get_item(id))
    }
}

/// The values of an `Item` row, which `GetItemInfoInstant` reads.
#[derive(Clone, Copy)]
pub(crate) struct ItemKind {
    pub class: u8,
    pub subclass: u8,
    pub inventory_type: u8,
    /// 0: the client has no icon for the item.
    pub icon: u32,
}

pub(crate) fn item_kind(id: u32) -> Option<ItemKind> {
    let table = client_table();
    if let Some(row) = table.row(id) {
        return Some(ItemKind {
            class: row.class,
            subclass: row.subclass,
            inventory_type: row.inventory_type,
            icon: row.icon,
        });
    }
    table.item_only_row(id).map(|row| ItemKind {
        class: row.class,
        subclass: row.subclass,
        inventory_type: row.inventory_type,
        icon: row.icon,
    })
}

pub(crate) fn detailed_item_kind(item: &ItemInfo) -> ItemKind {
    ItemKind {
        class: item.item_class.unwrap_or(15),
        subclass: item.item_subclass.unwrap_or(0),
        inventory_type: item.inventory_type,
        icon: item.icon_file_data_id,
    }
}

/// No item of Era, Anniversary and Forever has a socket.
#[cfg(not(any(
    feature = "profile-retail",
    feature = "client-mists",
    feature = "client-wrath"
)))]
fn socket_types(_item_id: u32) -> [u8; 3] {
    [0; 3]
}

/// The table has no flags, stats, artifact or gem properties: the detailed row gives them.
fn item_from_row(id: u32, row: ItemRow) -> ItemInfo {
    let detail = detailed_item(id);
    ItemInfo {
        name: row.name,
        quality: row.quality,
        item_level: row.item_level,
        required_level: row.required_level,
        inventory_type: row.inventory_type,
        sell_price: row.sell_price,
        stackable: row.stackable,
        bonding: row.bonding,
        expansion_id: row.expansion_id,
        icon_file_data_id: row.icon,
        item_class: Some(row.class),
        item_subclass: Some(row.subclass),
        flags_0: detail.and_then(|item| item.flags_0),
        flags_1: detail.and_then(|item| item.flags_1),
        flags_3: detail.and_then(|item| item.flags_3),
        stat_percent_editor: detail.map_or([0; 10], |item| item.stat_percent_editor),
        stat_modifier_bonus_stat: detail.map_or([-1; 10], |item| item.stat_modifier_bonus_stat),
        artifact_id: detail.map_or(0, |item| item.artifact_id),
        socket_types: socket_types(id),
        gem_properties: detail.map_or(0, |item| item.gem_properties),
    }
}

fn detailed_item(id: u32) -> Option<&'static ItemInfo> {
    #[cfg(any(
        feature = "retail-12-1-5",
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
