pub(super) use sim_combat::lua_api::globals::real::interaction_dialogs::duel::register_admin;
pub(super) use sim_combat::lua_api::globals::real::interaction_dialogs::duel::register_all;
#[cfg(not(feature = "client-wrath"))]
pub(super) use sim_combat::lua_api::globals::real::interaction_dialogs::duel::register_outgoing;
