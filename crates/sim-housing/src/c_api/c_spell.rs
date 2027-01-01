#[cfg(any(feature = "retail-12-0-5", not(feature = "client-wrath")))]
pub(crate) use sim_base::c_api::c_spell::read_public_spell_identifier_at;
#[cfg(feature = "retail-12-0-5")]
pub(crate) use sim_base::c_api::c_spell::read_spell_identifier_value;
