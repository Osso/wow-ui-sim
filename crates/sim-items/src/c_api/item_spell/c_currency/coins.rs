//! Coin texts and coin icons of `C_CurrencyInfo`.
//!
//! VERIFIED on Retail, PTR, Forever and Mists (clean-room 507). INFERRED: the same on Era,
//! Anniversary and Wrath. Contract: `docs/specs/coin-texts.md`.

use crate::c_api::global_val;
use crate::c_api::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::methods::{create_string, val_to_string};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// INFERRED from the generated documentation: the return is named `result`.
const ICON_USAGE: &str = "Usage: local result = C_CurrencyInfo.GetCoinIcon(amount)";
const TEXT_USAGE: &str = "Usage: local result = C_CurrencyInfo.GetCoinText(amount [, separator])";
const TEXTURE_USAGE: &str =
    "Usage: local result = C_CurrencyInfo.GetCoinTextureString(amount [, fontHeight])";

const DEFAULT_FONT_HEIGHT: i32 = 14;
const DENOMINATIONS: [&str; 3] = ["GOLD", "SILVER", "COPPER"];

/// The first amount that is too large for each icon.
const ICON_STEPS: [(u64, u32); 5] = [
    (10, 133_788),
    (100, 133_789),
    (1_000, 133_786),
    (10_000, 133_787),
    (100_000, 133_784),
];
const LARGEST_ICON: u32 = 133_785;

pub(super) fn get_coin_icon(state: &mut LuaState) -> LuaResult<u32> {
    let amount = read_amount(state, ICON_USAGE)?;
    state.push(Val::Num(f64::from(icon_for(amount))));
    Ok(1)
}

pub(super) fn get_coin_text(state: &mut LuaState) -> LuaResult<u32> {
    let amount = read_amount(state, TEXT_USAGE)?;
    let separator = Option::<String>::from_stack(state, 2)?;
    let text = coin_text(state, amount, separator.as_deref().unwrap_or(", "));
    push_text(state, &text)
}

pub(super) fn get_coin_texture_string(state: &mut LuaState) -> LuaResult<u32> {
    let amount = read_amount(state, TEXTURE_USAGE)?;
    let height = read_font_height(state)?;
    let text = coin_texture_text(state, amount, height);
    push_text(state, &text)
}

fn read_amount(state: &LuaState, usage: &str) -> LuaResult<u64> {
    Ok(read_usage_number(state, 1, NumberKind::Money, usage)? as u64)
}

fn read_font_height(state: &LuaState) -> LuaResult<i32> {
    if stack_val(state, 2).is_nil() {
        return Ok(DEFAULT_FONT_HEIGHT);
    }
    Ok(read_usage_number(state, 2, NumberKind::Int32, TEXTURE_USAGE)? as i32)
}

fn push_text(state: &mut LuaState, text: &str) -> LuaResult<u32> {
    let text = create_string(state, text);
    state.push(text);
    Ok(1)
}

fn icon_for(amount: u64) -> u32 {
    ICON_STEPS
        .iter()
        .find(|(limit, _)| amount < *limit)
        .map_or(LARGEST_ICON, |(_, icon)| *icon)
}

/// The nonzero gold, silver and copper parts with the prefix of their global strings.
fn coin_parts(amount: u64) -> impl Iterator<Item = (&'static str, u64)> {
    let counts = [amount / 10_000, amount / 100 % 100, amount % 100];
    DENOMINATIONS
        .into_iter()
        .zip(counts)
        .filter(|(_, count)| *count > 0)
}

/// The words come from the live globals `GOLD_AMOUNT` and so on. The client passes the low 32 bits
/// of each part.
pub(crate) fn coin_text(state: &mut LuaState, amount: u64, separator: &str) -> String {
    coin_parts(amount)
        .map(|(name, count)| fill_format(state, &format!("{name}_AMOUNT"), &[count as i32]))
        .collect::<Vec<_>>()
        .join(separator)
}

/// Zero, or a part above the signed 32-bit limit, gives one copper coin with the count 0.
fn coin_texture_text(state: &mut LuaState, amount: u64, height: i32) -> String {
    let parts: Option<Vec<_>> = coin_parts(amount)
        .map(|(name, count)| i32::try_from(count).ok().map(|count| (name, count)))
        .collect();
    parts
        .filter(|parts| !parts.is_empty())
        .unwrap_or_else(|| vec![("COPPER", 0)])
        .into_iter()
        .map(|(name, count)| {
            let key = format!("{name}_AMOUNT_TEXTURE");
            fill_format(state, &key, &[count, height, height])
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A raw read of the live global, as in the client. The result for a removed global is UNKNOWN;
/// it is an empty text here.
fn fill_format(state: &mut LuaState, global: &str, numbers: &[i32]) -> String {
    let format = global_val(state, global);
    let format = val_to_string(state, format).unwrap_or_default();
    numbers.iter().fold(format, |text, number| {
        text.replacen("%d", &number.to_string(), 1)
    })
}
