//! The dungeon lock requests. VERIFIED on Mists and Retail (clean room answer 645), INFERRED on the other
//! clients: the world entry requests the player locks itself, and the two functions return whether the call
//! passed the throttle. INFERRED: the requests before one timer tick share one reply, which shows the
//! current lock state of the host. See `docs/specs/default-scenario.md`.
use crate::lua_api::methods::borrow_state_mut;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// The functions do not read their arguments (VERIFIED).
fn request(state: &mut LuaState, player: bool) -> LuaResult<u32> {
    let admitted = {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_now();
        let requests = &mut sim.lfd_lock_requests;
        let throttle = if player {
            &mut requests.player_throttle
        } else {
            &mut requests.party_throttle
        };
        let admitted = throttle.admits(now);
        if admitted {
            requests.send(player);
        }
        admitted
    };
    state.push(Val::Bool(admitted));
    Ok(1)
}

fn player(state: &mut LuaState) -> LuaResult<u32> {
    request(state, true)
}

fn party(state: &mut LuaState) -> LuaResult<u32> {
    request(state, false)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "RequestLFDPlayerLockInfo", player)?;
    LuaApiMut::register_function(lua, "RequestLFDPartyLockInfo", party)?;
    Ok(())
}
