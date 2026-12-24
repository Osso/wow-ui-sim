//! The PvP flag of the player on Wrath, Mists, Era and Anniversary.
//!
//! `/pvp` calls `TogglePVP`; the player menu calls `SetPVP`. Turning PvP off keeps the
//! flag and starts a countdown. No event clears the flag at the end of the countdown.

#[cfg(classic_client_api)]
use crate::lua_api::globals::real::protected_globals::refuse_tainted_caller;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
#[cfg(classic_client_api)]
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
#[cfg(classic_client_api)]
use rilua::Val;
use rilua::vm::state::LuaState;

/// The flag stays for this time after the player turns PvP off.
const UNFLAG_MS: u32 = 300_000;

/// What `GetPVPDesired` returns: the choice of the player, not the flag.
pub(crate) fn is_desired(sim: &SimState) -> bool {
    sim.player.pvp_enabled && !sim.pvp_timer_running
}

/// Mists `PvpInfoDocumentation.lua:405, 424`; Era and Anniversary `:414, 433`.
#[cfg(classic_client_api)]
pub(super) fn register(state: &mut LuaState, ns: super::GcRef<super::Table>) -> LuaResult<()> {
    use crate::lua_bridge::table_set_rust_fn_static;
    table_set_rust_fn_static(state, ns, "SetPVP", set_pvp)?;
    table_set_rust_fn_static(state, ns, "TogglePVP", toggle_restricted_pvp)
}

/// `C_PvP.SetPVP(enablePVP)`. The player menu passes 1 and nil.
#[cfg(classic_client_api)]
fn set_pvp(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let enable = !matches!(stack_val(state, 1), Val::Nil | Val::Bool(false));
    choose(state, enable)
}

/// The documentation declares `HasRestrictions` for both members.
#[cfg(classic_client_api)]
fn toggle_restricted_pvp(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    toggle_pvp(state)
}

/// `TogglePVP()`: a global on Wrath, a member of `C_PvP` on the other clients.
pub(crate) fn toggle_pvp(state: &mut LuaState) -> LuaResult<u32> {
    let enable = !is_desired(&*borrow_state(state)?);
    choose(state, enable)
}

pub(crate) fn choose(state: &mut LuaState, enable: bool) -> LuaResult<u32> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        match enable {
            true => flag_player(&mut sim),
            false => start_unflag_countdown(&mut sim),
        }
    };
    if changed {
        let player = create_string(state, "player");
        dispatch_event_now(state, "PLAYER_FLAGS_CHANGED", &[player])?;
        dispatch_event_now(state, "UNIT_FACTION", &[player])?;
    }
    Ok(0)
}

fn flag_player(sim: &mut SimState) -> bool {
    let changed = !is_desired(sim);
    sim.player.pvp_enabled = true;
    sim.pvp_timer_running = false;
    changed
}

fn start_unflag_countdown(sim: &mut SimState) -> bool {
    let changed = is_desired(sim);
    if changed {
        sim.pvp_timer_running = true;
        sim.pvp_timer_deadline_ms = sim.cached_clock_ms().wrapping_add(UNFLAG_MS);
    }
    changed
}
