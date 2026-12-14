//! Host-supplied encounter records. No native catalog IDs are assumed.
use crate::lua_api::methods::{borrow_state, create_table_with_fields, table_set_num};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{state::LuaState, table::Table};
use rilua::{LuaResult, Val};

/// VERIFIED Forever Q8: these fields plus encounterEventID form the result.
/// The simulator stores encounterEventID as the map key.
#[derive(Debug, Clone, Copy)]
pub struct EncounterEvent {
    pub enabled: bool,
    pub spell_id: u32,
    pub icon_file_id: u32,
    pub severity: u32,
    pub icons: u32,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_EncounterEvents")?;
    table_set_rust_fn_static(state, ns, "GetEventList", list)?;
    table_set_rust_fn_static(state, ns, "HasEventInfo", has_info)?;
    table_set_rust_fn_static(state, ns, "GetEventInfo", info)
}

fn list(state: &mut LuaState) -> LuaResult<u32> {
    let ids: Vec<_> = borrow_state(state)?
        .encounter_events
        .keys()
        .copied()
        .collect();
    let array = state.gc.alloc_table(Table::with_sizes(ids.len(), 0));
    for (index, id) in ids.into_iter().enumerate() {
        table_set_num(state, array, (index + 1) as f64, Val::Num(f64::from(id)));
    }
    state.push(Val::Table(array));
    Ok(1)
}

pub(crate) fn contains(state: &LuaState, id: u32) -> LuaResult<bool> {
    Ok(borrow_state(state)?.encounter_events.contains_key(&id))
}

fn has_info(state: &mut LuaState) -> LuaResult<u32> {
    let present = match u32::from_stack(state, 1) {
        Ok(id) => contains(state, id)?,
        Err(_) => false,
    };
    state.push(Val::Bool(present));
    Ok(1)
}

fn info(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let Ok(id) = u32::try_from(id) else {
        return Ok(0);
    };
    let row = borrow_state(state)?.encounter_events.get(&id).copied();
    let Some(row) = row else { return Ok(0) };
    let result = create_table_with_fields(
        state,
        &[
            ("encounterEventID", Val::Num(f64::from(id))),
            ("enabled", Val::Bool(row.enabled)),
            ("spellID", Val::Num(f64::from(row.spell_id))),
            ("iconFileID", Val::Num(f64::from(row.icon_file_id))),
            ("severity", Val::Num(f64::from(row.severity))),
            ("icons", Val::Num(f64::from(row.icons))),
        ],
    );
    state.push(result);
    Ok(1)
}
