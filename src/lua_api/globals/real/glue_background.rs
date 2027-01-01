#[cfg(feature = "client-ptr")]
pub(crate) use sim_social::lua_api::globals::real::glue_background::register_background_only;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(feature = "client-ptr")]
pub(crate) use sim_social::lua_api::globals::real::glue_background::register_model_ffx_only;
