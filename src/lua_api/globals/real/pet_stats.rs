#[cfg(modern_retail_api)]
pub use sim_base::lua_api::globals::real::pet_stats::PetCombatStats;
pub use sim_combat::lua_api::globals::real::pet_stats::register_all;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_combat::lua_api::globals::real::pet_stats::set_pet_combat_stats;
