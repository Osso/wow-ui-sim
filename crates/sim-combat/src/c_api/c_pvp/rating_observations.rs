#[cfg(all(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    modern_retail_api
))]
pub(crate) use sim_base::c_api::c_pvp::rating_observations::arena_record;
#[cfg(all(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    modern_retail_api
))]
pub(crate) use sim_base::c_api::c_pvp::rating_observations::valid_bracket;
