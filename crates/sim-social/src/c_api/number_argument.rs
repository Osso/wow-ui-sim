pub(crate) use sim_base::c_api::number_argument::NumberKind;
pub(crate) use sim_base::c_api::number_argument::checked_number;
pub(crate) use sim_base::c_api::number_argument::number_or_reason;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::c_api::number_argument::read_usage_number;
#[cfg(all(modern_retail_api, not(feature = "client-wrath")))]
pub(crate) use sim_base::c_api::number_argument::truncated_integer;
