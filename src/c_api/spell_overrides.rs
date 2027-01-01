#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::spell_overrides::overridden_spell;
#[cfg(not(modern_retail_api))]
pub(crate) use sim_base::c_api::spell_overrides::overridden_spell;
pub(crate) use sim_base::c_api::spell_overrides::slot_spell;
