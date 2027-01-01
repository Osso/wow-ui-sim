#[cfg(all(
    any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath",
        classic_client_api
    ),
    feature = "retail-12-1-5"
))]
pub(crate) use sim_social::c_api::c_battle_net::blocked::set_blocked;
