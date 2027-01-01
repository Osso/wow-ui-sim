#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::spell_overrides::replacement;
#[cfg(not(modern_retail_api))]
pub(crate) use sim_base::c_api::spell_overrides::replacement;
