#[cfg(feature = "weather-state")]
pub(crate) use sim_system::c_api::c_weather::register;
#[cfg(not(feature = "weather-state"))]
pub(crate) use sim_system::c_api::c_weather::register;
#[cfg(feature = "weather-state")]
pub(crate) use sim_system::c_api::c_weather::set_weather;
