pub use sim_combat::spell_cast_times::cast_time_ms;
#[cfg(feature = "client-mists")]
pub(crate) use sim_combat::spell_cast_times::player_cast_time_ms;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) use sim_combat::spell_cast_times::player_cast_time_ms;
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
pub(crate) use sim_combat::spell_cast_times::player_cast_time_ms;
