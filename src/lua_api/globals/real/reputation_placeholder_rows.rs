//! `GetFactionInfo` results without a faction record.
//!
//! VERIFIED on Mists 5.5.4 (clean room requests 102 and 104). INFERRED on Wrath, Era and
//! Anniversary.

use crate::lua_api::methods::create_string;
use rilua::Val;
use rilua::vm::state::LuaState;

/// `standingID, barMin, barMax, barValue`.
const LOWEST_STANDING: [Val; 4] = [Val::Num(1.0), Val::Num(0.0), Val::Num(0.0), Val::Num(0.0)];

/// The "Inactive" and "Other" headers have faction ID 0 and no faction record.
pub(crate) fn push_header_without_record(state: &mut LuaState, name: Val, collapsed: bool) -> u32 {
    let mut row = vec![name, create_string(state, "")];
    row.extend(LOWEST_STANDING);
    row.extend([
        Val::Nil,
        Val::Nil,
        Val::Bool(true),
        Val::Bool(collapsed),
        Val::Nil,
        Val::Nil,
        Val::Nil,
    ]);
    // The Wrath panel reads 13 values: no faction ID.
    if !cfg!(feature = "client-wrath") {
        row.push(Val::Num(0.0));
    }
    push_row(state, &row)
}

pub(crate) fn push_missing_row(state: &mut LuaState) -> u32 {
    let mut row = vec![Val::Nil; 2];
    row.extend(LOWEST_STANDING);
    row.extend([Val::Nil; 7]);
    push_row(state, &row)
}

/// Push the results of one row and return their number.
pub(crate) fn push_row(state: &mut LuaState, values: &[Val]) -> u32 {
    for &value in values {
        state.push(value);
    }
    values.len() as u32
}
