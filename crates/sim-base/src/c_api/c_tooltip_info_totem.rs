//! WM94 sections 3/9: stored totem name and native-duration-style time text.

use crate::c_api::helpers::global_val;
use crate::lua_api::methods::call_function_state;
use crate::lua_api::methods::val_to_string;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

fn select_remaining_unit(milliseconds: u32) -> (&'static str, u32) {
    let seconds = milliseconds.div_ceil(1000);
    match seconds {
        129601.. => ("SPELL_TIME_REMAINING_DAYS", seconds.div_ceil(86400)),
        5401.. => ("SPELL_TIME_REMAINING_HOURS", seconds.div_ceil(3600)),
        91.. => ("SPELL_TIME_REMAINING_MIN", seconds.div_ceil(60)),
        _ => ("SPELL_TIME_REMAINING_SEC", seconds),
    }
}

/// Localized duration text shared with the brawl tooltip's EMULATED ends-in
/// row; the unit selection and upward rounding are WM94 §9's Totem contract.
pub fn format_remaining_time(state: &mut LuaState, milliseconds: u32) -> LuaResult<String> {
    let (key, count) = select_remaining_unit(milliseconds);
    let template = global_val(state, key);
    let formatter = global_val(state, "format");
    let value = call_function_state(state, formatter, &[template, rilua::Val::Num(count.into())])?;
    val_to_string(state, value)
        .ok_or_else(|| rilua::runtime_error("GetTotem: localized formatter did not return text"))
}
