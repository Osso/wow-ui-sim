pub(crate) use sim_system::lua_api::globals::real::widget_metatables::frame_metatable;
#[cfg(feature = "retail-12-1-5")]
pub(crate) use sim_system::lua_api::globals::real::widget_metatables::register;
#[cfg(not(feature = "retail-12-1-5"))]
pub(crate) use sim_system::lua_api::globals::real::widget_metatables::register;
