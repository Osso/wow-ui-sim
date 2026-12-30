//! Arguments and results that the garrison functions share.

use super::number_argument::{NumberKind, read_usage_number};
use crate::global_strings::get_global_string;
use crate::lua_api::globals::real::merchant_purchases::{Cost, affordable, pay_costs};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The ID in argument 1.
pub(super) fn required_id(state: &LuaState, usage: &str) -> LuaResult<u32> {
    read_usage_number(state, 1, NumberKind::Int32, usage).map(|id| id as u32)
}

pub(super) fn nonzero(value: u32) -> Option<u32> {
    (value != 0).then_some(value)
}

pub(super) fn push_number(state: &mut LuaState, value: impl Into<f64>) {
    state.push(Val::Num(value.into()));
}

pub(super) fn push_optional_number(state: &mut LuaState, value: Option<u32>) {
    state.push(value.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
}

pub(super) fn push_optional_text(state: &mut LuaState, text: Option<&str>) {
    let value = text.map_or(Val::Nil, |text| create_string(state, text));
    state.push(value);
}

/// Takes the price and tells about it. Returns whether the player could pay.
pub(super) fn pay(state: &mut LuaState, copper: u64, costs: &[Cost]) -> LuaResult<bool> {
    {
        let mut sim = borrow_state_mut(state)?;
        if !affordable(&sim, copper, costs, 1) {
            return Ok(false);
        }
        pay_costs(&mut sim, costs, 1);
        sim.player.money -= copper as i64;
    }
    if !costs.is_empty() {
        dispatch_event_now(state, "CURRENCY_DISPLAY_UPDATE", &[])?;
    }
    if copper > 0 {
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    }
    Ok(true)
}

/// A duration as the garrison shows it: at most two units, the smaller one only when it counts.
pub(super) fn duration_text(seconds: i64) -> String {
    let (minutes, hours, days) = (seconds / 60, seconds / 3600, seconds / 86_400);
    let (name, first, second) = match (days, hours % 24, minutes % 60) {
        (0, 0, 0) => ("GARRISON_DURATION_SECONDS", seconds, 0),
        (0, 0, minutes) => ("GARRISON_DURATION_MINUTES", minutes, 0),
        (0, hours, 0) => ("GARRISON_DURATION_HOURS", hours, 0),
        (0, hours, minutes) => ("GARRISON_DURATION_HOURS_MINUTES", hours, minutes),
        (days, 0, _) => ("GARRISON_DURATION_DAYS", days, 0),
        (days, hours, _) => ("GARRISON_DURATION_DAYS_HOURS", days, hours),
    };
    get_global_string(name)
        .unwrap_or_default()
        .replacen("%d", &first.to_string(), 1)
        .replacen("%d", &second.to_string(), 1)
}

#[cfg(test)]
mod tests {
    use super::duration_text;

    #[test]
    fn a_duration_has_at_most_two_units() {
        let texts = [59, 60, 3_600, 5_400, 86_400, 90_000].map(duration_text);
        let day = "1 |4day:days;";
        let expected = ["59 sec", "1 min", "1 hr", "1 hr 30 min", day];
        assert_eq!(texts[..5], expected);
        assert_eq!(texts[5], format!("{day} 1 hr"));
    }
}
