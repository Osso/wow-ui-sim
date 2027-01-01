#[cfg(all(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "retail-12-1-5"
))]
pub(super) use sim_base::c_api::c_tooltip_info_currency::FLAGS_0_ACCOUNT_WIDE;
#[cfg(all(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "retail-12-1-5"
))]
pub(crate) use sim_base::c_api::c_tooltip_info_currency::base_currency_tooltip_inputs;
