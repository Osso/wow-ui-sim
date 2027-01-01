#[cfg(feature = "client-wowforever")]
pub(super) use sim_quests::lua_api::globals::instance_info::apply_supplied_mirror_event;
pub use sim_quests::lua_api::globals::instance_info::register_all;
mod saved_admin;
pub(crate) use saved_admin::register_admin;
