#[cfg(any(modern_retail_api, classic_client_api))]
use sim_base::lua_api::globals::real::battle_net_friends::friend_at;
#[cfg(any(modern_retail_api, classic_client_api))]
use sim_base::lua_api::globals::real::battle_net_friends::primary_account;
#[cfg(any(modern_retail_api, classic_client_api))]
pub mod group_requests;
pub mod requests;
