#[cfg(not(feature = "retail-12-0-5"))]
pub(crate) use sim_base::lua_api::globals::unit_probes::is_player_or_their_pet;
#[cfg(all(
    any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath",
        classic_client_api
    ),
    any(modern_retail_api, classic_client_api)
))]
pub(crate) use sim_base::lua_api::globals::unit_probes::resolve_unit_is_player;
