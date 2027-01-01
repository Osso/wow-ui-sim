pub use sim_base::c_api::c_housing::current_house::HouseInfo;
#[cfg(not(feature = "client-wrath"))]
pub(super) use sim_housing::c_api::c_housing::current_house::register;
