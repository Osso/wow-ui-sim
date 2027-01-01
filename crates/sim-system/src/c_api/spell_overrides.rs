#[cfg(modern_retail_api)]
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::c_api::spell_overrides::replacement;
#[cfg(not(modern_retail_api))]
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::c_api::spell_overrides::replacement;
