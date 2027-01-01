use crate::lua_api::state::SimState;

/// What `IsPVPTimerRunning` returns: the timer flag, not the time.
pub fn is_timer_running(sim: &SimState) -> bool {
    sim.player.present && sim.pvp_timer_running
}

/// Time to the deadline, or nothing if it is reached.
pub fn time_left_ms(sim: &SimState) -> Option<u32> {
    let left = sim
        .pvp_timer_deadline_ms
        .wrapping_sub(sim.cached_clock_ms());
    ((left as i32) > 0).then_some(left)
}

/// What `GetPVPTimer` returns, in milliseconds. VERIFIED on Retail and Mists (clean-room answer 191).
pub fn timer_value_ms(sim: &SimState) -> u32 {
    if !sim.player.present {
        0
    } else if !sim.pvp_timer_running {
        301_000
    } else {
        time_left_ms(sim).map_or(999, |left| left + 1_000)
    }
}
