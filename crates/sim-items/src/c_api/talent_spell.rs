#[cfg(feature = "client-mists")]
pub use sim_base::c_api::talent_spell::spell_id_for_talent;
#[cfg(not(feature = "client-mists"))]
#[cfg(any(feature = "client-mists", modern_retail_api))]
pub use sim_base::c_api::talent_spell::spell_id_for_talent;
