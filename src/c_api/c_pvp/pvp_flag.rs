//! The PvP choice, flag and countdown of the player: one state for all clients.
//! See `docs/specs/classic-player-commands.md`.
//!
//! `player.pvp_enabled` is the choice, `player.pvp_actual` the flag. `/pvp` calls `TogglePVP` and
//! the player menu calls `SetPVP`. Turning PvP off keeps the flag and starts a countdown. The
//! client never clears a flag by its clock (clean-room answer 191); [`end_countdown`] is the
//! simulated server.

#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::globals::real::protected_globals::refuse_tainted_caller;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
#[cfg(not(feature = "client-wrath"))]
use rilua::Val;
use rilua::vm::state::LuaState;

/// The flag stays for this time after the player turns PvP off.
const UNFLAG_MS: u32 = 300_000;

/// What `IsPVPTimerRunning` returns: the timer flag, not the time.
pub(crate) fn is_timer_running(sim: &SimState) -> bool {
    sim.player.present && sim.pvp_timer_running
}

/// Time to the deadline, or nothing if it is reached.
fn time_left_ms(sim: &SimState) -> Option<u32> {
    let left = sim
        .pvp_timer_deadline_ms
        .wrapping_sub(sim.cached_clock_ms());
    ((left as i32) > 0).then_some(left)
}

/// What `GetPVPTimer` returns, in milliseconds. VERIFIED on Retail and Mists (clean-room answer 191).
pub(crate) fn timer_value_ms(sim: &SimState) -> u32 {
    if !sim.player.present {
        0
    } else if !sim.pvp_timer_running {
        301_000
    } else {
        time_left_ms(sim).map_or(999, |left| left + 1_000)
    }
}

fn write_timer(sim: &mut SimState, running: bool, deadline_ms: u32) -> bool {
    let changed = sim.pvp_timer_running != running || sim.pvp_timer_deadline_ms != deadline_ms;
    sim.pvp_timer_running = running;
    sim.pvp_timer_deadline_ms = deadline_ms;
    changed
}

/// `A_Admin.SetPVPTimer(running, deadlineMs)`.
pub(crate) fn supply_timer(state: &mut LuaState, running: bool, deadline_ms: u32) -> LuaResult<()> {
    let changed = write_timer(&mut *borrow_state_mut(state)?, running, deadline_ms);
    if changed {
        fire_player_event(state, "PVP_TIMER_UPDATE")?;
    }
    Ok(())
}

/// INFERRED: at the deadline the server clears the PvP flag and the timer flag in one update.
pub(crate) fn end_countdown(state: &mut LuaState) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        if !sim.pvp_timer_running || time_left_ms(&sim).is_some() {
            return Ok(());
        }
        sim.player.pvp_actual = false;
        write_timer(&mut sim, false, 0);
    }
    publish_flags(state, true)
}

/// VERIFIED: the timer event comes before the flags event. INFERRED: `UNIT_FACTION` is last; the
/// player frames read the PvP flag from it.
fn publish_flags(state: &mut LuaState, timer_changed: bool) -> LuaResult<()> {
    if timer_changed {
        fire_player_event(state, "PVP_TIMER_UPDATE")?;
    }
    fire_player_event(state, "PLAYER_FLAGS_CHANGED")?;
    fire_player_event(state, "UNIT_FACTION")
}

fn fire_player_event(state: &mut LuaState, event: &str) -> LuaResult<()> {
    let player = create_string(state, "player");
    dispatch_event_now(state, event, &[player])
}

/// `PvpInfoDocumentation.lua`: Retail and Forever `:1205, 1260`, Mists `:405, 424`, Era and
/// Anniversary `:414, 433`.
#[cfg(not(feature = "client-wrath"))]
pub(super) fn register(state: &mut LuaState, ns: super::GcRef<super::Table>) -> LuaResult<()> {
    use crate::lua_bridge::table_set_rust_fn_static;
    table_set_rust_fn_static(state, ns, "SetPVP", set_pvp)?;
    table_set_rust_fn_static(state, ns, "TogglePVP", toggle_restricted_pvp)
}

/// `C_PvP.SetPVP(enablePVP)`. The player menu passes 1 and nil.
#[cfg(not(feature = "client-wrath"))]
fn set_pvp(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let enable = !matches!(stack_val(state, 1), Val::Nil | Val::Bool(false));
    choose(state, enable)
}

/// The documentation declares `HasRestrictions` for both members.
#[cfg(not(feature = "client-wrath"))]
fn toggle_restricted_pvp(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    toggle_pvp(state)
}

/// `TogglePVP()`: a global on Wrath, a member of `C_PvP` on the other clients.
pub(crate) fn toggle_pvp(state: &mut LuaState) -> LuaResult<u32> {
    let enable = !borrow_state_mut(state)?.player.pvp_enabled;
    choose(state, enable)
}

/// The answer of the simulated server to a request (INFERRED).
pub(crate) fn choose(state: &mut LuaState, enable: bool) -> LuaResult<u32> {
    let timer_changed = {
        let mut sim = borrow_state_mut(state)?;
        if sim.player.pvp_enabled == enable {
            return Ok(0);
        }
        sim.player.pvp_enabled = enable;
        if enable {
            sim.player.pvp_actual = true;
            write_timer(&mut sim, false, 0)
        } else {
            let deadline_ms = sim.cached_clock_ms().wrapping_add(UNFLAG_MS);
            write_timer(&mut sim, true, deadline_ms)
        }
    };
    publish_flags(state, timer_changed)?;
    Ok(0)
}
