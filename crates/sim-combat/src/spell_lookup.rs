//! Lookups in the spell table of the client. See `docs/specs/client-spell-table.md`.

pub use crate::spells::get_spell;
pub(crate) use sim_base::spell_lookup::effect_count;
pub use sim_base::spell_lookup::get_spell_icon;
pub use sim_base::spell_lookup::get_spell_name;
pub use sim_base::spell_lookup::has_flag;
pub use sim_base::spell_lookup::spell_exists;
