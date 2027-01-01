//! Movement probe globals reading from `PlayerState.movement`.
//!
//! Migrates 5 entries off generic stubs:
//!
//! - `IsPlayerMoving()` — `player.movement.moving`
//! - `IsMounted()`      — `player.movement.mounted`
//! - `IsFlying()`       — `player.movement.flying`
//! - `IsFalling()`      — `player.movement.falling`
//! - `IsSwimming()`     — `player.movement.swimming`

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn is_player_moving(state: &mut LuaState) -> LuaResult<u32> {
    let moving = borrow_state(state)?.player.movement.moving;
    state.push(Val::Bool(moving));
    Ok(1)
}

fn is_mounted(state: &mut LuaState) -> LuaResult<u32> {
    let mounted = borrow_state(state)?.player.movement.mounted;
    state.push(Val::Bool(mounted));
    Ok(1)
}

fn is_flying(state: &mut LuaState) -> LuaResult<u32> {
    let flying = borrow_state(state)?.player.movement.flying;
    state.push(Val::Bool(flying));
    Ok(1)
}

fn is_falling(state: &mut LuaState) -> LuaResult<u32> {
    let falling = borrow_state(state)?.player.movement.falling;
    state.push(Val::Bool(falling));
    Ok(1)
}

fn is_swimming(state: &mut LuaState) -> LuaResult<u32> {
    let swimming = borrow_state(state)?.player.movement.swimming;
    state.push(Val::Bool(swimming));
    Ok(1)
}

fn is_submerged(state: &mut LuaState) -> LuaResult<u32> {
    let submerged = borrow_state(state)?.player.movement.swimming;
    state.push(Val::Bool(submerged));
    Ok(1)
}

fn is_stealthed(state: &mut LuaState) -> LuaResult<u32> {
    let stealthed = borrow_state(state)?.is_stealthed();
    state.push(Val::Bool(stealthed));
    Ok(1)
}

fn is_advanced_flyable_area(state: &mut LuaState) -> LuaResult<u32> {
    let flyable = borrow_state(state)?.world.flyable_area;
    state.push(Val::Bool(flyable));
    Ok(1)
}

fn is_drivable_area(state: &mut LuaState) -> LuaResult<u32> {
    let _ = borrow_state(state)?;
    state.push(Val::Bool(false));
    Ok(1)
}

fn is_indoors(state: &mut LuaState) -> LuaResult<u32> {
    let _ = borrow_state(state)?;
    state.push(Val::Bool(false));
    Ok(1)
}

fn is_outdoors(state: &mut LuaState) -> LuaResult<u32> {
    let _ = borrow_state(state)?;
    state.push(Val::Bool(true));
    Ok(1)
}

/// World X, world Y, 0 and the instance map ID (VERIFIED: clean room 657). UNVERIFIED: in an
/// instance the coordinates are nil, and a unit without a known position gives nil and map 0.
fn unit_position(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let (position, map) = {
        let sim = borrow_state(state)?;
        match crate::c_api::c_map::unit_world_position(&sim, &unit) {
            Some(_) if sim.world.in_instance => (None, sim.world.instance_id),
            Some((map, position)) => (Some(position), map),
            None => (None, 0),
        }
    };
    let values = match position {
        Some((x, y)) => [x, y, 0.0].map(|value| Val::Num(f64::from(tenths(value)))),
        None => [Val::Nil; 3],
    };
    for value in values {
        state.push(value);
    }
    state.push(Val::Num(f64::from(map)));
    Ok(4)
}

/// VERIFIED (clean room 657): a coordinate has one decimal, in single precision.
fn tenths(value: f32) -> f32 {
    (value * 10.0).round() * 0.1
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "IsPlayerMoving", is_player_moving)?;
    LuaApiMut::register_function(lua, "IsMounted", is_mounted)?;
    LuaApiMut::register_function(lua, "IsFlying", is_flying)?;
    LuaApiMut::register_function(lua, "IsFalling", is_falling)?;
    LuaApiMut::register_function(lua, "IsSwimming", is_swimming)?;
    LuaApiMut::register_function(lua, "IsSubmerged", is_submerged)?;
    LuaApiMut::register_function(lua, "IsStealthed", is_stealthed)?;
    LuaApiMut::register_function(lua, "IsAdvancedFlyableArea", is_advanced_flyable_area)?;
    LuaApiMut::register_function(lua, "IsDrivableArea", is_drivable_area)?;
    LuaApiMut::register_function(lua, "IsIndoors", is_indoors)?;
    LuaApiMut::register_function(lua, "IsOutdoors", is_outdoors)?;
    LuaApiMut::register_function(lua, "UnitPosition", unit_position)?;
    Ok(())
}
