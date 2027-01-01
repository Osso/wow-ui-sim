pub(crate) use sim_base::c_api::number_argument::NumberKind;
#[cfg(all(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    modern_retail_api
))]
pub(crate) use sim_base::c_api::number_argument::checked_number;
pub(crate) use sim_base::c_api::number_argument::number_or_reason;
pub(crate) use sim_base::c_api::number_argument::passed_arguments;
pub(crate) use sim_base::c_api::number_argument::read_number;
pub(crate) use sim_base::c_api::number_argument::read_usage_number;
pub(crate) use sim_base::c_api::number_argument::truncated_integer;
