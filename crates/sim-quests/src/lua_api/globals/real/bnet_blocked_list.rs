#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub(super) use sim_base::lua_api::globals::real::bnet_blocked_list::account_id;
