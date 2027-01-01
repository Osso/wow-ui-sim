//! Lookups in the spell table of the client. See `docs/specs/client-spell-table.md`.

#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub use crate::spells::get_spell;
pub use sim_base::spell_lookup::get_spell_name;
pub use sim_base::spell_lookup::spell_exists;
