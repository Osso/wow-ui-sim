//! Lookups in the spell table of the client. See `docs/specs/client-spell-table.md`.

pub use crate::spells::get_spell;
pub use sim_base::spell_lookup::get_spell_icon;
pub use sim_base::spell_lookup::get_spell_name;
pub use sim_base::spell_lookup::has_flag;
pub use sim_base::spell_lookup::spell_exists;
use sim_data_profile::spell_table;

/// The size of the effect list of a spell of the client.
pub(crate) fn effect_count(id: u32) -> Option<u32> {
    let row = spell_table::client_table().row(id)?;
    Some(row.effect_count.into())
}
