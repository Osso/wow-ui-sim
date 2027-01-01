//! The texts of the changes, such as "+5 Stamina" with a green "+5" (clean room answer 339, 3 d: VERIFIED on Mists;
//! INFERRED on the other clients, whose stock manager adds the same texts to the tooltip).

use super::model::Change;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::item_values::stats::TotalKind;
use crate::lua_api::global_colors::client_color_argb;
use crate::lua_api::globals::missing_surface::tooltip_info::{format_text, global_text};
use crate::lua_api::methods::{borrow_state, create_string};
use crate::spell_description_resolver::amount_text::plain_integer_text;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// Wrath has neither the stat colors nor the format string, so its style is INFERRED.
const IS_WRATH: bool = matches!(ACTIVE, ClientProfile::Wrath);
const INCREASE: &str = if IS_WRATH {
    "GREEN_FONT_COLOR"
} else {
    "INCREASE_STAT_COLOR"
};
const DECREASE: &str = if IS_WRATH {
    "RED_FONT_COLOR"
} else {
    "DECREASE_STAT_COLOR"
};

pub fn change_texts(state: &mut LuaState, changes: &[Change]) -> LuaResult<Vec<String>> {
    changes
        .iter()
        .map(|change| change_text(state, change))
        .collect()
}

fn change_text(state: &mut LuaState, change: &Change) -> LuaResult<String> {
    let label = &change.label;
    let color = if change.amount > 0.0 {
        INCREASE
    } else {
        DECREASE
    };
    let color = client_color_argb(state, color)
        .ok_or_else(|| runtime_error(format!("a comparison requires {color}")))?;
    match &change.kind {
        TotalKind::DamagePerSecond => Ok(format!("|c{color:08x}{:+.1}|r {label}", change.amount)),
        TotalKind::Stat(_) => match change.per_percent {
            Some(rating) => percent_text(state, color, change.amount / rating, label),
            None => stat_text(state, color, change.amount as i32, label),
        },
        TotalKind::Socket(name) => {
            let label =
                format!(r"|TInterface\ItemSocketingFrame\UI-EmptySocket-{name}.blp:12|t  {label}");
            // Answer 661, 15: VERIFIED for a lost socket on Retail, INFERRED for the rest.
            if ACTIVE.shares_retail_12_api() {
                return stat_text(state, color, change.amount as i32, &label);
            }
            Ok(label)
        }
    }
}

fn stat_text(state: &mut LuaState, color: u32, amount: i32, label: &str) -> LuaResult<String> {
    let size = plain_integer_text(&*borrow_state(state)?, amount.saturating_abs());
    let format = if IS_WRATH {
        "|c%s%c%s|r %s".to_owned()
    } else {
        required_text(state, "TOOLTIP_ITEM_COMPARE_FORMAT")?
    };
    row_text(state, &format, color, amount > 0, &size, label)
}

/// VERIFIED (answer 661, 15): some ratings of Forever have this format. INFERRED: those that its tooltip shows in
/// percent, with the same decimal.
fn percent_text(state: &mut LuaState, color: u32, percent: f64, label: &str) -> LuaResult<String> {
    let format = required_text(state, "TOOLTIP_ITEM_COMPARE_FORMAT_PERCENTAGE")?;
    let size = format!("{:.1}", percent.abs());
    row_text(state, &format, color, percent > 0.0, &size, label)
}

fn required_text(state: &mut LuaState, name: &str) -> LuaResult<String> {
    global_text(state, name).ok_or_else(|| runtime_error(format!("a comparison requires {name}")))
}

fn row_text(
    state: &mut LuaState,
    format: &str,
    color: u32,
    is_gain: bool,
    size: &str,
    label: &str,
) -> LuaResult<String> {
    let sign = if is_gain { b'+' } else { b'-' };
    let args = [
        create_string(state, &format!("{color:08x}")),
        Val::Num(f64::from(sign)),
        create_string(state, size),
        create_string(state, label),
    ];
    format_text(state, format, &args)
}
