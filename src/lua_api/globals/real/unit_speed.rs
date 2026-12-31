//! Player speed query backed by movement flags and configured capabilities.

use crate::c_api::c_secrets::push_stat_number;
use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
use crate::lua_api::globals::unit_misc::guid_for_unit;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state_types::{MovementSpeeds, MovementState};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

/// 3.3.5a gives the current speed only; patch 4.2 added the other three (warcraft.wiki.gg).
const RETURNED_SPEEDS: usize = if cfg!(feature = "client-wrath") { 1 } else { 4 };

fn get_unit_speed(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let speeds = resolve_unit_snapshot(&sim, &unit)
        .filter(|resolved| resolved.guid == guid_for_unit(&sim, "player"))
        .map(|_| {
            let speeds = &sim.player.movement_speeds;
            let current = current_speed(&sim.player.movement, speeds);
            [current, speeds.run, speeds.flight, speeds.swim]
        })
        .unwrap_or_default();
    drop(sim);
    for speed in &speeds[..RETURNED_SPEEDS] {
        push_stat_number(state, *speed)?;
    }
    Ok(RETURNED_SPEEDS as u32)
}

fn current_speed(movement: &MovementState, speeds: &MovementSpeeds) -> f64 {
    if !movement.moving {
        return 0.0;
    }
    // VERIFIED (R88h229, Retail 70688): flight takes priority over swimming.
    let flies_first = cfg!(feature = "retail-12-1-5");
    if movement.flying && (flies_first || !movement.swimming) {
        return speeds.flight;
    }
    if movement.swimming {
        return speeds.swim;
    }
    if movement.walking {
        return speeds.walk.min(speeds.run);
    }
    speeds.run
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetUnitSpeed", get_unit_speed)
}
