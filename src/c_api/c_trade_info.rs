pub(crate) use sim_system::c_api::c_trade_info::cancel_trade_accept;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_system::c_api::c_trade_info::pickup_trade_money;
pub(crate) use sim_system::c_api::c_trade_info::register_admin;
#[cfg(not(feature = "client-wrath"))]
mod namespace;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use namespace::register;
