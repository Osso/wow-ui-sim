//! Cast completion, healing, and spec change logic.

use crate::lua_api::game_data::CastingState;

/// Take the completed cast and its resolved recipient before dispatching callbacks.
pub fn take_completed_cast(
    state: &std::rc::Rc<std::cell::RefCell<crate::lua_api::SimState>>,
) -> Option<CastingState> {
    let mut s = state.borrow_mut();
    let c = s.casting.as_ref()?;
    let now = s.clock_elapsed().as_secs_f64();
    if now < c.end_time() {
        return None;
    }
    s.casting.take()
}

/// The end events of a completed cast. The Classic order is INFERRED from Mists (clean room
/// request 106, item 6). The order of Retail, PTR and Forever is not traced.
pub const COMPLETION_EVENTS: [&str; 2] = if crate::client_profile::ACTIVE.shares_retail_12_api() {
    ["UNIT_SPELLCAST_STOP", "UNIT_SPELLCAST_SUCCEEDED"]
} else {
    ["UNIT_SPELLCAST_SUCCEEDED", "UNIT_SPELLCAST_STOP"]
};
