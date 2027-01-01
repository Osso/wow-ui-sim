#[cfg(classic_client_api)]
pub(super) use sim_items::lua_api::globals::real::merchant_repair::can_merchant_repair;
#[cfg(modern_retail_api)]
pub(crate) use sim_items::lua_api::globals::real::merchant_repair::register_all;
