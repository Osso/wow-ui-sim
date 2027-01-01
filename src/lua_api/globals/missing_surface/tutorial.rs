pub(crate) use sim_system::lua_api::globals::missing_surface::tutorial::can_reset_tutorials;
#[cfg(not(feature = "client-wrath"))]
pub(super) use sim_system::lua_api::globals::missing_surface::tutorial::clear_tutorials;
pub(crate) use sim_system::lua_api::globals::missing_surface::tutorial::flag_tutorial;
pub(super) use sim_system::lua_api::globals::missing_surface::tutorial::get_tutorials_enabled;
pub(crate) use sim_system::lua_api::globals::missing_surface::tutorial::is_tutorial_flagged;
pub(super) use sim_system::lua_api::globals::missing_surface::tutorial::register_tutorial_surface;
pub(crate) use sim_system::lua_api::globals::missing_surface::tutorial::reset_tutorials;
