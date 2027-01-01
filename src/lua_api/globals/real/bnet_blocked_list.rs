#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub(super) use sim_base::lua_api::globals::real::bnet_blocked_list::account_id;
#[cfg(not(feature = "client-wrath"))]
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub(super) use sim_social::lua_api::globals::real::bnet_blocked_list::is_blocked;
pub(crate) use sim_social::lua_api::globals::real::bnet_blocked_list::register_all;
