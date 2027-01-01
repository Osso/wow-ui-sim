#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::lua_api::globals::real::cursor_presentation::hide_repair_cursor;
pub(crate) use sim_base::lua_api::globals::real::cursor_presentation::hide_targeting;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_frames::lua_api::globals::real::cursor_presentation::in_repair_mode;
pub(crate) use sim_frames::lua_api::globals::real::cursor_presentation::register_all;
#[cfg(classic_client_api)]
pub(crate) use sim_frames::lua_api::globals::real::cursor_presentation::register_merchant_cursors;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_frames::lua_api::globals::real::cursor_presentation::show_buyback_sell_cursor;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_frames::lua_api::globals::real::cursor_presentation::show_repair_cursor;
