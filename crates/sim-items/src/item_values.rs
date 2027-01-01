//! Damage, delay, armor, block and resistances of an item at an item level. The tooltip and the weapon
//! values of spell texts read them here. See `docs/specs/item-values.md`.

#[cfg(all(
    any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wrath",
        feature = "client-mists"
    ),
    test
))]
use crate::client_profile::ACTIVE;
#[cfg(all(
    any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wrath",
        feature = "client-mists"
    ),
    test
))]
use crate::client_profile::ClientProfile;
use sim_base::item_values::AMMUNITION;
pub(crate) use sim_base::item_values::Damage;
pub(crate) use sim_base::item_values::ItemValues;
use sim_base::item_values::WEAPON;
pub(crate) use sim_base::item_values::item_values;
use sim_base::item_values::reads_the_row;

pub mod levels;
mod lines;
pub mod stats;

use lines::row_resistances;
pub(crate) use lines::{Tone, ValueLine, damage_and_armor_lines, resistance_lines};

#[cfg(test)]
mod tests;
