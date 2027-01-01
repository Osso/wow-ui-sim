#[cfg(feature = "action-spell-range")]
pub(super) use sim_combat::lua_api::globals::combat_verbs::refusal::is_out_of_range;
#[cfg(not(feature = "action-spell-range"))]
pub(super) use sim_combat::lua_api::globals::combat_verbs::refusal::is_out_of_range;
