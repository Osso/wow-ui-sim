//! Legacy spell flyout globals.
//!
//! `GetFlyoutInfo` and `GetFlyoutSlotInfo` wrap the state-backed `C_SpellBook`
//! flyout queries. `GetCallPetSpellInfo` (all clients but Wrath) reads host-supplied
//! spell/index candidates and current-player pet names.

#[cfg(modern_retail_api)]
use crate::c_api::helpers::parse_numeric_string;
#[cfg(modern_retail_api)]
use rilua::LuaResult;
#[cfg(not(feature = "client-wrath"))]
#[cfg(modern_retail_api)]
use rilua::Val;
#[cfg(modern_retail_api)]
use rilua::vm::state::LuaState;

#[cfg(modern_retail_api)]
pub fn numeric(state: &LuaState, value: Val) -> Option<f64> {
    match value {
        Val::Num(number) => Some(number),
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|value| parse_numeric_string(value.data())),
        _ => None,
    }
}

#[cfg(modern_retail_api)]
pub fn signed_integer(number: f64) -> LuaResult<i32> {
    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&number) {
        return Err(rilua::runtime_error(format!(
            "integer overflow attempting to store {number:.6}"
        )));
    }
    Ok(number.trunc() as i32)
}
