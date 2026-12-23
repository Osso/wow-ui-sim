//! `GetFactionInfo` results without a faction record.
//!
//! VERIFIED on Mists 5.5.4 (clean room requests 102 and 104). INFERRED on Wrath, Era and
//! Anniversary.

use rilua::Val;
use rilua::vm::state::LuaState;

/// The "Inactive" and "Other" headers have faction ID 0 and no faction record.
pub(crate) fn push_header_without_record(state: &mut LuaState, name: Val, collapsed: bool) -> u32 {
    state.push(name);
    let description = crate::lua_api::methods::create_string(state, "");
    state.push(description);
    push_lowest_standing(state);
    for value in [
        Val::Nil,
        Val::Nil,
        Val::Bool(true),
        Val::Bool(collapsed),
        Val::Nil,
        Val::Nil,
        Val::Nil,
        Val::Num(0.0),
    ] {
        state.push(value);
    }
    14
}

pub(crate) fn push_missing_row(state: &mut LuaState) -> u32 {
    state.push(Val::Nil);
    state.push(Val::Nil);
    push_lowest_standing(state);
    for _ in 0..7 {
        state.push(Val::Nil);
    }
    13
}

/// `standingID, barMin, barMax, barValue`.
fn push_lowest_standing(state: &mut LuaState) {
    for value in [1.0, 0.0, 0.0, 0.0] {
        state.push(Val::Num(value));
    }
}
