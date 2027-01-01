#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::seconds_formatter::is_formatter;
#[cfg(feature = "native-duration-formatting")]
pub mod units;
