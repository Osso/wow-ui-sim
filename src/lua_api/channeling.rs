pub(crate) use sim_combat::lua_api::channeling::tick;
#[cfg(feature = "player-cast-durations")]
mod inputs;

#[cfg(modern_retail_api)]
pub(crate) mod release;

#[cfg(feature = "player-cast-durations")]
pub(crate) use inputs::{
    start_channel, start_empower, stop_channel, update_channel, update_empower,
};
