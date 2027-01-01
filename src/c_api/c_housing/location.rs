pub use sim_base::c_api::c_housing::location::LocationState;
pub(super) use sim_housing::c_api::c_housing::location::register;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_housing::c_api::c_housing::location::register_name_admin;
