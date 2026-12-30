//! The finished numbers of the item row (answers 379 and 380).

use super::{ARMOR, Damage, ItemValues, modifier_of};
use sim_data_profile::item_value_table::{RowDamage, client_table};

pub(super) fn with_row_values(values: ItemValues, id: u32) -> ItemValues {
    let modifier = modifier_of(id, values.class, values.delay_ms);
    let damages = client_table()
        .row_damages(id)
        .map(|row| damage(&row, values.delay_ms, modifier))
        .collect();
    // VERIFIED (answer 381): only armor adds its modifier, without decimals.
    let added = if values.class == ARMOR {
        client_table().modifier(id)
    } else {
        0.0
    };
    ItemValues {
        damages,
        armor: client_table().row_armor(id).map_or(0, i32::from) + added as i32,
        armor_is_raised: added > 0.0,
        ..values
    }
}

/// VERIFIED (answer 379): the order and the single precision. 17103 has a minimum of 63.999996.
fn with_modifier(damage: f32, delay_ms: u16, modifier: f32) -> f32 {
    let per_second = 1000.0 / f32::from(delay_ms);
    (per_second * damage + modifier).max(1.0) / per_second
}

/// Only the first damage has the modifier.
fn damage(row: &RowDamage, delay_ms: u16, modifier: Option<f32>) -> Damage {
    let modifier = modifier.filter(|_| row.place == 0);
    let limit = |value: u16| {
        let value = f32::from(value);
        modifier.map_or(value, |modifier| with_modifier(value, delay_ms, modifier))
    };
    Damage {
        minimum: limit(row.minimum),
        maximum: limit(row.maximum),
        school: row.school,
    }
}
