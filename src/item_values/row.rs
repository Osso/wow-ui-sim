//! The finished numbers of the item row (answers 379 and 380).

use super::{Damage, ItemValues, modifier_of, with_modifier};
use sim_data_profile::item_value_table::{RowDamage, client_table};

pub(super) fn with_row_values(values: ItemValues, id: u32) -> ItemValues {
    let modifier = modifier_of(id, values.class, values.delay_ms);
    let damages = client_table()
        .row_damages(id)
        .map(|row| damage(&row, values.delay_ms, modifier))
        .collect();
    ItemValues {
        damages,
        armor: client_table().row_armor(id).map_or(0, i32::from),
        ..values
    }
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
