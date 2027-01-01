//! The numbers of the tables by item level (answer 369).

use super::{AMMUNITION, ARMOR, Damage, ItemValues, SHIELD, modifier_of};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::ItemInfo;
use sim_data_profile::item_value_table::{LevelTable, WeaponRow, client_table};

const IS_FOREVER: bool = matches!(ACTIVE, ClientProfile::WowForever);

pub(super) fn with_level_values(
    values: ItemValues,
    weapon: Option<&WeaponRow>,
    id: u32,
    item: &ItemInfo,
    level: u16,
) -> ItemValues {
    let level = u32::from(level);
    let armor = armor(item, level);
    ItemValues {
        damages: weapon
            .map(|weapon| damage(weapon, id, item, level))
            .into_iter()
            .collect(),
        armor,
        block: block(item, level, armor),
        ..values
    }
}

fn damage(weapon: &WeaponRow, id: u32, item: &ItemInfo, level: u32) -> Damage {
    let class = item.item_class.unwrap_or_default();
    let per_second = damage_per_second(weapon, item, level);
    // The table of ammunition has the damage itself.
    let average = if class == AMMUNITION {
        per_second
    } else {
        per_second * f32::from(weapon.delay_ms) / 1000.0
    };
    let half = weapon.variance / 2.0;
    let modifier = modifier_of(id, class, weapon.delay_ms);
    let limit = |value: f32| {
        let value = value.floor().max(1.0);
        modifier.map_or(value, |modifier| {
            with_modifier(value, weapon.delay_ms, modifier)
        })
    };
    Damage {
        minimum: limit(average * (1.0 - half)),
        maximum: limit(average * (1.0 + half) + 0.5),
        school: weapon.school,
    }
}

/// VERIFIED (answer 381): the order and the single precision.
fn with_modifier(damage: f32, delay_ms: u16, modifier: f32) -> f32 {
    let per_second = 1000.0 / f32::from(delay_ms);
    let changed = (per_second * damage + modifier).max(1.0);
    (changed * (1.0 / per_second)).max(1.0)
}

/// 0 without a table: the damage is then 1 (VERIFIED for thrown weapons of Mists and Retail).
fn damage_per_second(weapon: &WeaponRow, item: &ItemInfo, level: u32) -> f32 {
    let Some(table) = damage_table(weapon, item) else {
        return 0.0;
    };
    let of_table = |table| by_quality(table, level, item.quality).unwrap_or_default();
    let reduction = if weapon.is_reduced {
        of_table(LevelTable::DamageOneHand) / 3.0
    } else {
        0.0
    };
    of_table(table) - reduction
}

/// Answer 369, A4.
fn damage_table(weapon: &WeaponRow, item: &ItemInfo) -> Option<LevelTable> {
    let one_hand = if weapon.is_caster {
        LevelTable::DamageOneHandCaster
    } else {
        LevelTable::DamageOneHand
    };
    let two_hand = if weapon.is_caster {
        LevelTable::DamageTwoHandCaster
    } else {
        LevelTable::DamageTwoHand
    };
    match item.inventory_type {
        13 | 21 | 22 => Some(one_hand),
        17 => Some(two_hand),
        15 | 25 | 26 => ranged_table(item.item_subclass?, two_hand),
        24 if IS_FOREVER => Some(LevelTable::DamageAmmo),
        _ => None,
    }
}

fn ranged_table(subclass: u8, two_hand: LevelTable) -> Option<LevelTable> {
    const BOW: u8 = 2;
    const GUN: u8 = 3;
    const THROWN: u8 = 16;
    const CROSSBOW: u8 = 18;
    const WAND: u8 = 19;
    match subclass {
        BOW | GUN | CROSSBOW if IS_FOREVER => Some(LevelTable::DamageRanged),
        BOW | GUN | CROSSBOW => Some(two_hand),
        WAND if IS_FOREVER => Some(LevelTable::DamageWand),
        WAND => Some(LevelTable::DamageOneHandCaster),
        THROWN if IS_FOREVER => Some(LevelTable::DamageThrown),
        _ => None,
    }
}

fn armor(item: &ItemInfo, level: u32) -> i32 {
    let value = match (item.item_class, item.item_subclass) {
        (Some(ARMOR), Some(SHIELD)) => by_quality(LevelTable::ArmorShield, level, item.quality),
        (Some(ARMOR), Some(material @ 1..=4)) => armor_of_material(item, level, material),
        _ => None,
    };
    rounded(value.unwrap_or_default()).max(0)
}

fn armor_of_material(item: &ItemInfo, level: u32, material: u8) -> Option<f32> {
    const CHEST: u8 = 5;
    const ROBE: u8 = 20;
    let slot = match item.inventory_type {
        ROBE => CHEST,
        slot @ (1 | 3 | 5..=10 | 16) => slot,
        _ => return None,
    };
    let column = usize::from(material - 1);
    let total = at_level(LevelTable::ArmorTotal, level, column)?;
    let quality = by_quality(LevelTable::ArmorQuality, level, item.quality)?;
    let location =
        client_table().level_value(LevelTable::ArmorLocation, u32::from(slot), column)?;
    Some(total * quality * location)
}

/// Answer 369, A6: Mists has no block line.
fn block(item: &ItemInfo, level: u32, armor: i32) -> i32 {
    const OFF_HAND_SHIELD: u8 = 14;
    if (item.item_class, item.item_subclass) != (Some(ARMOR), Some(SHIELD)) {
        return 0;
    }
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => (armor as f32 * 2.5) as i32,
        ClientProfile::WowForever if item.inventory_type == OFF_HAND_SHIELD => {
            let column = usize::from(item.quality.min(4));
            rounded(at_level(LevelTable::ShieldBlock, level, column).unwrap_or_default())
        }
        _ => 0,
    }
}

pub(super) fn rounded(value: f32) -> i32 {
    (value + 0.5).floor() as i32
}

/// Heirlooms (7) have the column of rare items. A higher quality has none.
fn by_quality(table: LevelTable, level: u32, quality: u8) -> Option<f32> {
    let column = if quality == 7 { 3 } else { quality };
    at_level(table, level, usize::from(column))
}

/// A level that the table does not have reads its last row; on Mists a level below 1 reads the first.
pub(super) fn at_level(table: LevelTable, level: u32, column: usize) -> Option<f32> {
    let last = client_table().last_level(table);
    let row = match level {
        0 if ACTIVE == ClientProfile::Mists => 1,
        0 => last,
        level => level.min(last),
    };
    client_table().level_value(table, row, column)
}
