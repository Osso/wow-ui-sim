use super::append_line;
use super::cooldown_text::time_left_text;
use crate::client_profile::ACTIVE;
use crate::lua_api::game_data::AuraInfo;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// No row of an aura has a type of its own.
pub const LINE_TYPE_NONE: f64 = 0.0;

/// An aura without an end has no such row; one past its end shows no time left.
pub fn append_time_left(state: &mut LuaState, tooltip: Val, aura: &AuraInfo) -> LuaResult<()> {
    let now = borrow_state(state)?.clock_elapsed().as_secs_f64();
    if aura.duration <= 0.0 {
        return Ok(());
    }
    let seconds = shown_seconds((aura.expiration_time - now).max(0.0));
    let text = time_left_text(state, "SPELL_TIME_REMAINING", seconds)?;
    append_line(state, tooltip, LINE_TYPE_NONE, &text, None);
    Ok(())
}

/// The last minute of an aura counts full seconds on Retail, PTR and Forever. Mists, and all longer
/// times, round up as the cooldown of a spell does.
fn shown_seconds(seconds: f64) -> f64 {
    let whole_milliseconds = (seconds * 1000.0).round() / 1000.0;
    if ACTIVE.shares_retail_12_api() && whole_milliseconds < 60.0 {
        whole_milliseconds.floor()
    } else {
        seconds
    }
}
