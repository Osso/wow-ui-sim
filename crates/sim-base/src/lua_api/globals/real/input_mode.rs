//! The input device that the player uses now.

use crate::lua_api::SimState;
use rilua::LuaResult;
#[cfg(any(feature = "client-wrath", feature = "client-wowforever"))]
use sim_input::InputInterfaceStyle;

/// Whether the last input came from a gamepad.
pub fn is_using_gamepad(sim: &SimState) -> LuaResult<bool> {
    #[cfg(any(feature = "client-wrath", feature = "client-wowforever"))]
    return Ok(sim.input_interface_style == InputInterfaceStyle::Gamepad);
    #[cfg(not(any(feature = "client-wrath", feature = "client-wowforever")))]
    return is_using_gamepad_with_overlap_window(sim);
}

#[cfg(not(any(feature = "client-wrath", feature = "client-wowforever")))]
// INFERRED: GamePadOverlapMouseMs gates the native last-input timestamp.
fn is_using_gamepad_with_overlap_window(sim: &SimState) -> LuaResult<bool> {
    let Some(timestamp) = sim
        .last_gamepad_input_timestamp
        .filter(|timestamp| *timestamp != 0)
    else {
        return Ok(false);
    };
    is_within_overlap_window(sim, timestamp)
}

pub fn is_within_overlap_window(sim: &SimState, timestamp: u32) -> LuaResult<bool> {
    let overlap_ms = sim
        .cvars
        .get("GamePadOverlapMouseMs")
        .ok_or_else(|| rilua::runtime_error("GamePadOverlapMouseMs CVar is unavailable"))?
        .parse::<u32>()
        .map_err(|_| {
            rilua::runtime_error("GamePadOverlapMouseMs CVar must be unsigned milliseconds")
        })?;
    let elapsed_ms = sim.cached_clock_ms().wrapping_sub(timestamp);
    Ok(elapsed_ms < overlap_ms)
}
