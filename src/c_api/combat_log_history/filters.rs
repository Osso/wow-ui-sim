use super::CombatLogValue;
use crate::c_api::c_combat_log::{flag_word, object_matches_filter};
use crate::lua_api::methods::{call_function_state, val_to_string};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(super) struct EventFilter {
    events: Option<String>,
    source: Endpoint,
    destination: Endpoint,
}

enum Endpoint {
    Any,
    Flags(u32),
    Guid(String),
    Invalid,
}

pub(super) fn read_filters(
    state: &mut LuaState,
    namespace: GcRef<Table>,
) -> LuaResult<Vec<EventFilter>> {
    let query = crate::c_api::global_val(state, "__wow_get_combat_log_event_filters");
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

pub(super) fn matches_entry(filters: &[EventFilter], entry: &[CombatLogValue]) -> bool {
    filters.is_empty() || filters.iter().any(|filter| filter.matches(entry))
}

/// Positions of source GUID, source flags, destination GUID and destination flags after
/// time and event. The 3.3.5 record has neither `hideCaster` nor raid flags.
const ENDPOINT_POSITIONS: [usize; 4] = if cfg!(feature = "client-wrath") {
    [2, 4, 5, 7]
} else {
    [3, 5, 7, 9]
};

impl EventFilter {
    fn matches(&self, entry: &[CombatLogValue]) -> bool {
        let event = match entry.get(1) {
            Some(CombatLogValue::String(event)) => Some(event.as_str()),
            _ => None,
        };
        let event_matches = self.events.as_ref().is_none_or(|events| {
            events
                .split(',')
                .any(|candidate| !candidate.is_empty() && Some(candidate) == event)
        });
        let [source, source_flags, destination, destination_flags] =
            ENDPOINT_POSITIONS.map(|position| entry.get(position));
        event_matches
            && self.source.matches(source, source_flags)
            && self.destination.matches(destination, destination_flags)
    }
}

impl Endpoint {
    fn matches(&self, guid: Option<&CombatLogValue>, flags: Option<&CombatLogValue>) -> bool {
        match self {
            Self::Any => true,
            Self::Invalid => false,
            Self::Guid(expected) => {
                matches!(guid, Some(CombatLogValue::String(guid)) if guid == expected)
            }
            Self::Flags(mask) => match flags {
                Some(CombatLogValue::Number(flags)) => flag_word(*flags as i64)
                    .is_some_and(|flags| object_matches_filter(*mask, flags)),
                _ => false,
            },
        }
    }
}
