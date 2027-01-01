use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_set_static;
use crate::lua_api::methods::val_to_string;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

// Enum.PingResult and Enum.PingSubjectType (PingConstantsDocumentation.lua).
pub const FAILED_GENERIC: u8 = 1;

/// WM38: the pending target GUID, position and transport GUID stored by hit-test
/// selection. The simulator has no world hit selection, so hosts supply it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PingPendingTarget {
    pub target_guid: String,
    pub position: [f32; 3],
    pub transport_guid: String,
}

/// WM38: the published table holds a numeric `result` and an optional `type`.
pub struct SendResult {
    result: u8,
    kind: Option<u8>,
}

impl SendResult {
    pub fn failed(result: u8) -> Self {
        Self { result, kind: None }
    }

    pub fn sent(kind: u8) -> Self {
        Self {
            result: 0,
            kind: Some(kind),
        }
    }
}

pub fn push_result(state: &mut LuaState, result: SendResult) -> LuaResult<u32> {
    let table = create_table(state);
    state.push(table);
    table_set_static(state, table, "result", Val::Num(f64::from(result.result)));
    if let Some(kind) = result.kind {
        table_set_static(state, table, "type", Val::Num(f64::from(kind)));
    }
    Ok(1)
}

pub fn read_number(state: &LuaState, value: Val) -> Option<f64> {
    match value {
        Val::Num(number) => Some(number),
        Val::Str(_) => val_to_string(state, value)?.trim().parse().ok(),
        _ => None,
    }
}
