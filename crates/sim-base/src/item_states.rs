//! Upgrade levels, crafting qualities, locks, durations and disenchant loot of items: `data/blizzard/item_states` from `tools/gen_item_states.py`.

use crate::client_profile::{ACTIVE, ClientProfile};
use std::collections::HashMap;
use std::sync::LazyLock;

/// The place of a bonus list on an upgrade track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UpgradeLevel {
    pub current: u32,
    pub highest: u32,
    /// The `SharedString` ID and the name of the track, if it has a name.
    pub track: Option<(u32, &'static str)>,
}

/// One condition of a lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockEntry {
    Item {
        id: u32,
        name: &'static str,
    },
    Skill {
        lock_type: u32,
        rank: u32,
        name: &'static str,
    },
}

type Columns = Vec<&'static str>;

/// The rows of a table by the number in their first column.
fn table(text: &'static str) -> HashMap<u32, Columns> {
    let rows = text.lines().filter(|line| !line.starts_with('#'));
    rows.map(|line| {
        let mut columns = line.split('\t');
        (
            number(columns.next().unwrap_or_default()),
            columns.collect(),
        )
    })
    .collect()
}

fn number(text: &str) -> u32 {
    text.parse().expect("a generated item state has numbers")
}

/// The upgrade level of an item with these bonus lists. Only Retail and PTR have them.
pub fn upgrade_level(bonus_lists: &[u32]) -> Option<UpgradeLevel> {
    static LEVELS: LazyLock<HashMap<u32, Columns>> = LazyLock::new(|| {
        table(include_str!(
            "../../../data/blizzard/item_states/upgrade_levels.tsv"
        ))
    });
    if !ACTIVE.uses_retail_model() {
        return None;
    }
    let row = bonus_lists.iter().find_map(|list| LEVELS.get(list))?;
    Some(UpgradeLevel {
        current: number(row[0]),
        highest: number(row[1]),
        track: (!row[3].is_empty()).then(|| (number(row[2]), row[3])),
    })
}

/// The crafting quality of an item, without that of a crafted copy. Only Retail and PTR have them.
pub fn item_crafting_quality(item_id: u32) -> Option<u32> {
    static QUALITIES: LazyLock<HashMap<u32, Columns>> = LazyLock::new(|| {
        table(include_str!(
            "../../../data/blizzard/item_states/item_qualities.tsv"
        ))
    });
    if !ACTIVE.uses_retail_model() {
        return None;
    }
    QUALITIES.get(&item_id).map(|row| number(row[0]))
}

/// The atlas of the small icon of a crafting quality.
pub fn crafting_quality_atlas(quality: u32) -> Option<&'static str> {
    static ATLASES: LazyLock<HashMap<u32, Columns>> = LazyLock::new(|| {
        table(include_str!(
            "../../../data/blizzard/item_states/crafting_qualities.tsv"
        ))
    });
    ATLASES.get(&quality).map(|row| row[0])
}

/// The conditions of the lock of an item, empty without a lock.
pub fn lock_of(item_id: u32) -> Vec<LockEntry> {
    static RETAIL: LazyLock<HashMap<u32, Columns>> = LazyLock::new(|| {
        table(include_str!(
            "../../../data/blizzard/item_states/locks_retail.tsv"
        ))
    });
    static FOREVER: LazyLock<HashMap<u32, Columns>> = LazyLock::new(|| {
        table(include_str!(
            "../../../data/blizzard/item_states/locks_wowforever.tsv"
        ))
    });
    let locks = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => &RETAIL,
        ClientProfile::WowForever => &FOREVER,
        _ => return Vec::new(),
    };
    let Some(row) = locks.get(&item_id) else {
        return Vec::new();
    };
    row[0].split('|').map(lock_entry).collect()
}

fn lock_entry(text: &'static str) -> LockEntry {
    if let Some(key) = text.strip_prefix("item:") {
        let (id, name) = key.split_once(':').expect("a key has an ID and a name");
        return LockEntry::Item {
            id: number(id),
            name,
        };
    }
    let mut parts = text.splitn(4, ':').skip(1);
    let mut next = || parts.next().expect("a skill entry has four parts");
    LockEntry::Skill {
        lock_type: number(next()),
        rank: number(next()),
        name: next(),
    }
}

/// The seconds that a new item exists, `None` for an item that stays.
pub fn duration_of(item_id: u32) -> Option<u32> {
    static RETAIL: LazyLock<HashMap<u32, Columns>> = LazyLock::new(|| {
        table(include_str!(
            "../../../data/blizzard/item_states/durations_retail.tsv"
        ))
    });
    static PTR: LazyLock<HashMap<u32, Columns>> = LazyLock::new(|| {
        table(include_str!(
            "../../../data/blizzard/item_states/durations_ptr.tsv"
        ))
    });
    static FOREVER: LazyLock<HashMap<u32, Columns>> = LazyLock::new(|| {
        table(include_str!(
            "../../../data/blizzard/item_states/durations_wowforever.tsv"
        ))
    });
    let durations = match ACTIVE {
        ClientProfile::Retail => &RETAIL,
        ClientProfile::Ptr => &PTR,
        ClientProfile::WowForever => &FOREVER,
        _ => return None,
    };
    durations.get(&item_id).map(|row| number(row[0]))
}

/// Whether the first effect of the spell is to disenchant an item.
pub fn is_disenchant_spell(spell_id: u32) -> bool {
    let spells = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => {
            include_str!("../../../data/blizzard/item_states/disenchant_spells_retail.tsv")
        }
        ClientProfile::WowForever => {
            include_str!("../../../data/blizzard/item_states/disenchant_spells_wowforever.tsv")
        }
        _ => return false,
    };
    spells.lines().any(|line| line.parse() == Ok(spell_id))
}

/// What the disenchant loot of an item depends on.
pub struct DisenchantKey {
    pub class: u8,
    pub subclass: u8,
    pub quality: u8,
    pub item_level: u16,
    pub expansion: u8,
}

/// Whether a row of the disenchant loot fits. A negative subclass fits each subclass, and the
/// expansion -2 fits each expansion.
pub fn has_disenchant_loot(key: &DisenchantKey) -> bool {
    let rows = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => {
            include_str!("../../../data/blizzard/item_states/disenchant_loot_retail.tsv")
        }
        ClientProfile::WowForever => {
            include_str!("../../../data/blizzard/item_states/disenchant_loot_wowforever.tsv")
        }
        _ => return false,
    };
    let mut rows = rows.lines().filter(|line| !line.starts_with('#'));
    rows.any(|row| disenchant_row_fits(row, key))
}

fn disenchant_row_fits(row: &str, key: &DisenchantKey) -> bool {
    const EACH_EXPANSION: i32 = -2;
    let columns = row.split('\t').map(|cell| cell.parse::<i32>());
    let columns: Result<Vec<_>, _> = columns.collect();
    let columns = columns.expect("generated disenchant loot has numbers");
    let [class, subclass, quality, lowest, highest, expansion] = columns[..] else {
        panic!("generated disenchant loot has six columns");
    };
    class == i32::from(key.class)
        && (subclass < 0 || subclass == i32::from(key.subclass))
        && quality == i32::from(key.quality)
        && (lowest..=highest).contains(&i32::from(key.item_level))
        && (expansion == EACH_EXPANSION || expansion == i32::from(key.expansion))
}
