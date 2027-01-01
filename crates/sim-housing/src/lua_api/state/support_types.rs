#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::lua_api::state::support_types::AlliedRaceRacialAbility;
pub use sim_base::lua_api::state::support_types::HousingState;
#[cfg(modern_retail_api)]
pub use sim_base::lua_api::state::support_types::PetActionSlot;
