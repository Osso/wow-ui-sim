#[cfg(any(
    all(
        any(
            feature = "retail-12-1-5",
            feature = "client-wowforever",
            feature = "client-wrath",
            classic_client_api
        ),
        classic_client_api
    ),
    modern_retail_api
))]
pub(crate) use sim_social::lua_api::globals::real::bnet_friend_index::register_all;
