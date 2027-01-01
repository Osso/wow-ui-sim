#[cfg(feature = "client-mists")]
pub use sim_base::c_api::talent_spell::spell_id_for_talent;
#[cfg(not(feature = "client-mists"))]
pub use sim_base::c_api::talent_spell::spell_id_for_talent;
pub(crate) use sim_base::c_api::talent_spell::trait_spell_id;
pub(crate) use sim_combat::c_api::talent_spell::definition_of_entry;
