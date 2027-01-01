#[cfg(ptr_forever_api)]
pub(crate) use sim_base::lua_api::globals::action_bar_api::bonus_bar_offset;
#[cfg(classic_client_api)]
pub use sim_base::lua_api::globals::action_bar_api::spell_cooldown_times;
