//! Damage, delay, armor, block and resistances of an item at an item level. The tooltip and the weapon
//! values of spell texts read them here. See `docs/specs/item-values.md`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::ItemInfo;
use sim_data_profile::item_value_table::client_table;

mod levels;
mod lines;
mod row;

pub(crate) use lines::{ValueLine, damage_and_armor_lines, resistance_lines};

const WEAPON: u8 = 2;
const ARMOR: u8 = 4;
const AMMUNITION: u8 = 6;
const SHIELD: u8 = 6;

/// The limits before the rounding of the tooltip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Damage {
    pub minimum: f32,
    pub maximum: f32,
    pub school: u8,
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct ItemValues {
    class: u8,
    /// 0 for an item that is not a weapon.
    pub delay_ms: u16,
    /// Only the row of an item has more than one.
    pub damages: Vec<Damage>,
    pub armor: i32,
    pub block: i32,
}

/// The values of the item at the level. A value that the item does not have is 0.
pub(crate) fn item_values(id: u32, item: &ItemInfo, level: u16) -> ItemValues {
    let class = item.item_class.unwrap_or_default();
    let weapon = client_table().weapon(id);
    let values = ItemValues {
        class,
        delay_ms: weapon.as_ref().map_or(0, |weapon| weapon.delay_ms),
        ..Default::default()
    };
    if reads_the_row() {
        row::with_row_values(values, id)
    } else {
        levels::with_level_values(values, weapon.as_ref(), id, item, level)
    }
}

/// VERIFIED for Mists, whose session level selects the tables, and for Retail and Forever (answer 369, A1).
/// INFERRED for Era, Anniversary and Wrath: the older branch of the Mists code reads the row.
fn reads_the_row() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::Wrath
    )
}

/// `QualityModifier` changes the damage per second, which is at least 1 after it. The order and the single
/// precision are of the client (answer 379): 17103 has a minimum of 63.999996.
fn with_modifier(damage: f32, delay_ms: u16, modifier: f32) -> f32 {
    let per_second = 1000.0 / f32::from(delay_ms);
    (per_second * damage + modifier).max(1.0) / per_second
}

/// The modifier of a weapon that has a delay.
fn modifier_of(id: u32, class: u8, delay_ms: u16) -> Option<f32> {
    let modifier = client_table().modifier(id);
    (class == WEAPON && delay_ms != 0 && modifier != 0.0).then_some(modifier)
}

#[cfg(test)]
mod tests;
