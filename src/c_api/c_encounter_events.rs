//! Host-supplied encounter records. No native catalog IDs are assumed.
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_table_with_fields, table_get, table_set_num,
};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::{state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

const SUPPLY_USAGE: &str = "Usage: A_Admin.SetEncounterEvent(encounterEventID \
    [, {spellID, severity, icons, iconFileID, enabled}])";

/// VERIFIED Forever Q8: these fields plus encounterEventID form the result.
/// The simulator stores encounterEventID as the map key. An `icon_file_id` of
/// zero reads as the icon of the spell. A dispel type is a bit of `icons`.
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

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetEncounterEvent", supply_event)
}

/// Adds or replaces one record; without a table it removes the record.
fn supply_event(state: &mut LuaState) -> LuaResult<u32> {
    let id = unsigned(stack_val(state, 1))?;
    match stack_val(state, 2) {
        Val::Nil => {
            borrow_state_mut(state)?.encounter_events.remove(&id);
        }
        info @ Val::Table(_) => {
            let row = supplied_row(state, info)?;
            borrow_state_mut(state)?.encounter_events.insert(id, row);
        }
        _ => return Err(runtime_error(SUPPLY_USAGE)),
    }
    Ok(0)
}

fn supplied_row(state: &mut LuaState, info: Val) -> LuaResult<EncounterEvent> {
    let enabled = match table_get(state, info, "enabled") {
        Val::Nil => true,
        Val::Bool(enabled) => enabled,
        _ => return Err(runtime_error(SUPPLY_USAGE)),
    };
    let spell_id = unsigned(table_get(state, info, "spellID"))?;
    let mut optional = |key| match table_get(state, info, key) {
        Val::Nil => Ok(0),
        value => unsigned(value),
    };
    Ok(EncounterEvent {
        enabled,
        spell_id,
        icon_file_id: optional("iconFileID")?,
        severity: optional("severity")?,
        icons: optional("icons")?,
    })
}

fn unsigned(value: Val) -> LuaResult<u32> {
    match value {
        Val::Num(value) if (0.0..=f64::from(u32::MAX)).contains(&value) && value.fract() == 0.0 => {
            Ok(value as u32)
        }
        _ => Err(runtime_error(SUPPLY_USAGE)),
    }
}

/// VERIFIED (clean-room 264): a zero icon reads as the icon of the spell. The
/// spell catalogue of the simulator is partial, so a spell that it lacks keeps
/// zero; native returns nothing only when the client has no spell record.
fn shown_icon(row: &EncounterEvent) -> u32 {
    match row.icon_file_id {
        0 => crate::spells::get_spell(row.spell_id).map_or(0, |spell| spell.icon_file_data_id),
        supplied => supplied,
    }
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
    let icon_file_id = shown_icon(&row);
    let result = create_table_with_fields(
        state,
        &[
            ("encounterEventID", Val::Num(f64::from(id))),
            ("enabled", Val::Bool(row.enabled)),
            ("spellID", Val::Num(f64::from(row.spell_id))),
            ("iconFileID", Val::Num(f64::from(icon_file_id))),
            ("severity", Val::Num(f64::from(row.severity))),
            ("icons", Val::Num(f64::from(row.icons))),
        ],
    );
    state.push(result);
    Ok(1)
}
