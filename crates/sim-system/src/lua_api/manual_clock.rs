//! Explicit environment clock. Real elapsed time remains the default.
use super::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};
pub(crate) use sim_base::lua_api::manual_clock::ManualClock;
use std::time::{Duration, Instant};

pub fn duration(seconds: f64) -> LuaResult<Duration> {
    Duration::try_from_secs_f64(seconds).map_err(|_| {
        runtime_error("manual clock seconds must be finite, nonnegative and representable")
    })
}

pub fn set_manual_clock(state: &mut LuaState) -> LuaResult<u32> {
    let elapsed = duration(f64::from_stack(state, 1)?)?;
    let mut sim = borrow_state_mut(state)?;
    if sim.manual_clock.is_some() {
        return Err(runtime_error("manual clock is already enabled"));
    }
    sim.manual_clock = Some(ManualClock {
        elapsed,
        now: Instant::now(),
    });
    Ok(0)
}

pub fn advance_clock(state: &LuaState, delta: Duration) -> LuaResult<()> {
    let clock = borrow_state(state)?
        .manual_clock
        .ok_or_else(|| runtime_error("AdvanceTime requires SetManualClock"))?;
    let elapsed = clock
        .elapsed
        .checked_add(delta)
        .ok_or_else(|| runtime_error("manual elapsed time overflow"))?;
    let now = clock
        .now
        .checked_add(delta)
        .ok_or_else(|| runtime_error("manual scheduling time overflow"))?;
    borrow_state_mut(state)?.manual_clock = Some(ManualClock { elapsed, now });
    Ok(())
}
