#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    any(modern_retail_api, classic_client_api)
))]
pub(crate) use sim_base::c_api::c_allied_races::create_color_mixin;
