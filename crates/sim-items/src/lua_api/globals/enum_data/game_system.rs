#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub use sim_base::lua_api::globals::enum_data::game_system::PLAYER_INTERACTION_TYPE;
