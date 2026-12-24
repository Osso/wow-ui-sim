//! The Mists currency tooltip: the name line and the amount lines.
//!
//! VERIFIED (clean room answer 110, Mists 5.5.4.70631): the line rules and the divided
//! amounts. INFERRED from Retail: the line colors and the red amount at a maximum.
//! UNKNOWN: a spacer line and digit grouping; neither is shown here.

use super::sources::tooltip_for_currency_title;
use crate::c_api::c_tooltip_info_currency::{append_formatted_currency_row, currency_color_prefix};
use crate::lua_api::globals::currency_data::mists::{currency_flags, shown_amount};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::CurrencyInfo;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `CurrencyDontShowTotalInTooltip` (CurrencyConstantsDocumentation.lua).
const FLAG_HIDE_AMOUNTS: u32 = 1 << 22;

/// A global string with the amount, and the maximum of a capped line.
type AmountLine = (&'static str, i32, Option<i32>);

/// `requested` is the caller's own amount; it does not change the amount lines.
pub(super) fn build(
    state: &mut LuaState,
    currency_id: i32,
    requested: Option<i32>,
) -> LuaResult<Option<Val>> {
    let info = borrow_state(state)?
        .currency_info
        .get(&currency_id)
        .cloned();
    let Some(info) = info else {
        return Ok(None);
    };
    let quantity = requested.unwrap_or(info.quantity);
    let tooltip =
        tooltip_for_currency_title(state, currency_id, &info.name, info.quality, quantity);
    let saved_top = state.top;
    state.push(tooltip);
    let color = super::named_color(state, "NORMAL_FONT_COLOR").unwrap_or((1.0, 0.82, 0.0));
    for line in amount_lines(&info) {
        append_amount_line(state, tooltip, line, color)?;
    }
    state.top = saved_top;
    Ok(Some(tooltip))
}

/// `discovered` marks the currencies the player has an entry for.
fn amount_lines(info: &CurrencyInfo) -> Vec<AmountLine> {
    if !info.discovered || currency_flags(info.currency_id) & FLAG_HIDE_AMOUNTS != 0 {
        return Vec::new();
    }
    let weekly_maximum = shown_amount(info.currency_id, info.max_weekly_quantity);
    let mut lines = Vec::new();
    if weekly_maximum > 0 {
        let earned = shown_amount(info.currency_id, info.quantity_earned_this_week);
        lines.push(("CURRENCY_WEEKLY_CAP", earned, Some(weekly_maximum)));
    }
    lines.extend(total_lines(info, weekly_maximum));
    lines
}

fn total_lines(info: &CurrencyInfo, weekly_maximum: i32) -> Vec<AmountLine> {
    let shown = |amount| shown_amount(info.currency_id, amount);
    let quantity = shown(info.quantity);
    let total_earned = shown(info.total_earned);
    let season = shown(info.season_quantity);
    let maximum = shown(info.max_quantity);
    let counts_earned = info.use_total_earned_for_max_qty;
    if maximum > 0 && counts_earned {
        return vec![
            ("CURRENCY_TOTAL", quantity, None),
            ("CURRENCY_TOTAL_CAP", total_earned, Some(maximum)),
        ];
    }
    let mut lines = Vec::new();
    if maximum > 0 {
        lines.push(("CURRENCY_TOTAL_CAP", quantity, Some(maximum)));
    }
    if season > 0 {
        lines.push(("CURRENCY_SEASON_TOTAL", season, None));
    }
    if weekly_maximum == 0 && maximum == 0 && !(counts_earned && season != 0) {
        let total = if counts_earned {
            total_earned
        } else {
            quantity
        };
        lines.push(("CURRENCY_TOTAL", total, None));
    }
    lines
}

fn amount_color(text: &str, at_cap: bool) -> &'static str {
    match (at_cap, text) {
        (false, _) => "HIGHLIGHT_FONT_COLOR",
        // VERIFIED (answer 177, Mists 70631): the weekly cap uses ERROR_COLOR.
        (true, "CURRENCY_WEEKLY_CAP") => "ERROR_COLOR",
        // UNKNOWN: no native use of RED_FONT_COLOR on Mists (answer 177).
        (true, _) => "RED_FONT_COLOR",
    }
}

fn append_amount_line(
    state: &mut LuaState,
    tooltip: Val,
    (text, amount, maximum): AmountLine,
    color: (f64, f64, f64),
) -> LuaResult<()> {
    let at_cap = maximum.is_some_and(|maximum| amount >= maximum);
    let prefix = currency_color_prefix(state, amount_color(text, at_cap));
    let mut values = vec![prefix, amount.to_string()];
    values.extend(maximum.map(|maximum| maximum.to_string()));
    append_formatted_currency_row(state, tooltip, text, &values, color)
}
