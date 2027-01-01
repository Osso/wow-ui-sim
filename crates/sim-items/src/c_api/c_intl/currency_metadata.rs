//! Catalogue-checked ICU4C currency metadata; native WoW/data equivalence is unverified.
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

use crate::c_api::intl_native::CurrencyNameStyle;
use crate::lua_bridge::stack_val;

pub fn read_style(state: &LuaState, index: i32) -> LuaResult<CurrencyNameStyle> {
    match stack_val(state, index) {
        Val::Num(0.0) => Ok(CurrencyNameStyle::Symbol),
        Val::Num(1.0) => Ok(CurrencyNameStyle::NarrowSymbol),
        Val::Num(2.0) => Ok(CurrencyNameStyle::Long),
        Val::Num(3.0) => Ok(CurrencyNameStyle::FormalSymbol),
        Val::Num(4.0) => Ok(CurrencyNameStyle::VariantSymbol),
        _ => Err(runtime_error(
            "currency name style must be an integer from 0 to 4",
        )),
    }
}
