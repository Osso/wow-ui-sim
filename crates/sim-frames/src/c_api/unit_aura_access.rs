#[cfg(any(feature = "client-wowforever", feature = "forbidden-aspects"))]
pub(crate) use sim_base::c_api::unit_aura_access::aura_access_mask_active;
#[cfg(all(feature = "forbidden-aspects", not(feature = "client-wowforever")))]
pub(crate) use sim_base::c_api::unit_aura_access::aura_access_restriction_active;
pub(crate) use sim_base::c_api::unit_aura_access::ensure_script_object_accessible;
