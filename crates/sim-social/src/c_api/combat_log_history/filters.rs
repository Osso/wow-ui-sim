use crate::c_api::c_combat_log::flag_word;
use crate::lua_api::methods::{call_function_state, val_to_string};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use sim_base::c_api::combat_log_history::filters::Endpoint;
pub(super) use sim_base::c_api::combat_log_history::filters::EventFilter;
pub(super) use sim_base::c_api::combat_log_history::filters::matches_entry;

pub(super) fn read_filters(
    state: &mut LuaState,
    namespace: GcRef<Table>,
) -> LuaResult<Vec<EventFilter>> {
    let query = crate::lua_api::methods::registry_get(state, "__wow_get_combat_log_event_filters");
    let Val::Function(_) = query else {
        return Ok(Vec::new());
    };
    let snapshot = call_function_state(state, query, &[Val::Table(namespace)])?;
    let Val::Table(snapshot) = snapshot else {
        return Ok(Vec::new());
    };
    let Some(records) = state.gc.tables.get(snapshot) else {
        return Ok(Vec::new());
    };
    let len = records.len(&state.gc.string_arena) as i64;
    Ok((1..=len)
        .filter_map(|index| read_filter(state, records.get_int(index)))
        .collect())
}

fn read_filter(state: &LuaState, row: Val) -> Option<EventFilter> {
    let Val::Table(row) = row else {
        return None;
    };
    let row = state.gc.tables.get(row)?;
    Some(EventFilter {
        events: val_to_string(state, row.get_int(1)),
        source: read_endpoint(state, row.get_int(2)),
        destination: read_endpoint(state, row.get_int(3)),
    })
}

fn read_endpoint(state: &LuaState, value: Val) -> Endpoint {
    match value {
        Val::Nil => Endpoint::Any,
        Val::Num(number) => flag_word(number as i64).map_or(Endpoint::Invalid, Endpoint::Flags),
        Val::Str(_) => val_to_string(state, value).map_or(Endpoint::Invalid, Endpoint::Guid),
        _ => Endpoint::Invalid,
    }
}
