use crate::c_api::cooldown_duration;
use crate::lua_api::SimState;
pub const NUM_ACTIONBAR_PAGES: i32 = 6;

/// 0 without a bonus bar.
pub fn bonus_bar_offset(bonus_bar_index: i32) -> i32 {
    (bonus_bar_index - NUM_ACTIONBAR_PAGES).max(0)
}

/// `(start, duration)` of the running cooldown that ends last, the global one included.
pub fn spell_cooldown_times(state: &SimState, spell_id: u32, now: f64) -> (f64, f64) {
    let end = |(start, duration): (f64, f64)| start + duration;
    let global = cooldown_duration::global_cooldown_of(state, spell_id)
        .filter(|&cooldown| end(cooldown) > now);
    let own = cooldown_duration::running_spell_cooldown(state, spell_id, now);
    match (global, own) {
        (Some(global), Some(own)) if end(own) > end(global) => own,
        (global, own) => global.or(own).unwrap_or((0.0, 0.0)),
    }
}
