#[cfg(any(
    any(feature = "client-wrath", classic_client_api),
    any(feature = "retail-12-1-5", feature = "client-wowforever")
))]
pub(crate) use sim_social::lua_api::globals::real::battle_net_account::register;
