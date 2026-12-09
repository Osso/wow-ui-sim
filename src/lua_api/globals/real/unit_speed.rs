//! Player speed query backed by movement flags and configured capabilities.

use crate::c_api::c_secrets::push_stat_number;
use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
use crate::lua_api::globals::unit_misc::guid_for_unit;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state_types::{MovementSpeeds, MovementState};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

fn get_unit_speed(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let speeds = resolve_unit_snapshot(&sim, &unit)
        .filter(|resolved| resolved.guid == guid_for_unit(&sim, "player"))
        .map(|_| {
            let speeds = &sim.player.movement_speeds;
            let current = current_speed(&sim.player.movement, speeds);
            (current, speeds.run, speeds.flight, speeds.swim)
        })
        .unwrap_or((0.0, 0.0, 0.0, 0.0));
    drop(sim);
    for speed in [speeds.0, speeds.1, speeds.2, speeds.3] {
        push_stat_number(state, speed)?;
    }
    Ok(4)
}

fn current_speed(movement: &MovementState, speeds: &MovementSpeeds) -> f64 {
    if !movement.moving {
        return 0.0;
    }
    // VERIFIED (R88h229, Retail 70688): flight takes priority over swimming.
    let flies_first = cfg!(feature = "client-retail");
    if movement.flying && (flies_first || !movement.swimming) {
        return speeds.flight;
    }
    if movement.swimming {
        return speeds.swim;
    }
    #[cfg(feature = "client-retail")]
    if movement.walking {
        return speeds.walk.min(speeds.run);
    }
    speeds.run
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetUnitSpeed", get_unit_speed)
}
