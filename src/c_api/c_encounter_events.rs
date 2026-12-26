//! Encounter records: the DB2 `EncounterEvent` rows of the client, under the
//! changes of the host.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_table_with_fields, table_get, table_set_num,
};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::{state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
use sim_data::encounter_events::{
    EncounterEventRow, PTR, PTR_ROWS_WITHOUT_SPELL, PTR_SPELL_ICONS, RETAIL,
    RETAIL_ROWS_WITHOUT_SPELL, RETAIL_SPELL_ICONS,
};
use std::collections::{BTreeMap, BTreeSet};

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

/// The records of one environment. The native rows stay in static data; only
/// the changes of the host are stored here.
#[derive(Debug, Default)]
pub struct EncounterEvents {
    /// `Some` adds or replaces a record, `None` removes a native row.
    changes: BTreeMap<u32, Option<EncounterEvent>>,
}

impl EncounterEvents {
    pub fn get(&self, id: u32) -> Option<EncounterEvent> {
        match self.changes.get(&id) {
            Some(change) => *change,
            None => native_record(id),
        }
    }

    /// The record that `GetEventInfo` describes. VERIFIED (clean-room 264): a
    /// native row whose spell has no record gives nothing. A host record is
    /// always described: the spell catalogue is partial and proves no absence.
    fn described(&self, id: u32) -> Option<EncounterEvent> {
        let unchanged = !self.changes.contains_key(&id);
        if unchanged && native_tables().without_spell.binary_search(&id).is_ok() {
            return None;
        }
        self.get(id)
    }

    pub fn insert(&mut self, id: u32, row: EncounterEvent) {
        self.changes.insert(id, Some(row));
    }

    pub fn remove(&mut self, id: u32) {
        self.changes.insert(id, None);
    }

    /// Ascending.
    fn ids(&self) -> BTreeSet<u32> {
        let mut ids: BTreeSet<u32> = native_rows().iter().map(|row| row.0).collect();
        for (&id, change) in &self.changes {
            if change.is_some() {
                ids.insert(id);
            } else {
                ids.remove(&id);
            }
        }
        ids
    }
}

/// The static data of one client.
#[derive(Default)]
struct NativeTables {
    rows: &'static [EncounterEventRow],
    /// `(spellID, iconFileID)` pairs of the spells of the rows.
    spell_icons: &'static [(u32, u32)],
    /// IDs of the rows whose spell has no record.
    without_spell: &'static [u32],
}

/// VERIFIED (2026-12-25): the Mists, Era and Forever client tables have no
/// rows. Anniversary is INFERRED from Era; Wrath is UNKNOWN.
fn native_tables() -> NativeTables {
    match ACTIVE {
        ClientProfile::Retail => NativeTables {
            rows: RETAIL,
            spell_icons: RETAIL_SPELL_ICONS,
            without_spell: RETAIL_ROWS_WITHOUT_SPELL,
        },
        ClientProfile::Ptr => NativeTables {
            rows: PTR,
            spell_icons: PTR_SPELL_ICONS,
            without_spell: PTR_ROWS_WITHOUT_SPELL,
        },
        _ => NativeTables::default(),
    }
}

pub(crate) fn native_rows() -> &'static [EncounterEventRow] {
    native_tables().rows
}

fn native_record(id: u32) -> Option<EncounterEvent> {
    let rows = native_rows();
    let index = rows.binary_search_by_key(&id, |row| row.0).ok()?;
    let (_, spell_id, severity, enabled, icons, icon_file_id) = rows[index];
    Some(EncounterEvent {
        enabled,
        spell_id,
        icon_file_id,
        severity,
        icons,
    })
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

/// VERIFIED (clean-room 264): a zero icon reads as the icon of the spell.
fn shown_icon(row: &EncounterEvent) -> u32 {
    match row.icon_file_id {
        0 => spell_icon(row.spell_id),
        own => own,
    }
}

/// The spells of the native rows are not in the spell catalogue. Their icons
/// stay in the encounter table, so that no other API reports these spells.
fn spell_icon(spell_id: u32) -> u32 {
    crate::spells::get_spell(spell_id)
        .map(|spell| spell.icon_file_data_id)
        .or_else(|| native_spell_icon(spell_id))
        .unwrap_or(0)
}

fn native_spell_icon(spell_id: u32) -> Option<u32> {
    let icons = native_tables().spell_icons;
    let index = icons.binary_search_by_key(&spell_id, |&(spell, _)| spell);
    Some(icons[index.ok()?].1)
}

fn list(state: &mut LuaState) -> LuaResult<u32> {
    let ids = borrow_state(state)?.encounter_events.ids();
    let array = state.gc.alloc_table(Table::with_sizes(ids.len(), 0));
    for (index, id) in ids.into_iter().enumerate() {
        table_set_num(state, array, (index + 1) as f64, Val::Num(f64::from(id)));
    }
    state.push(Val::Table(array));
    Ok(1)
}

pub(crate) fn contains(state: &LuaState, id: u32) -> LuaResult<bool> {
    Ok(borrow_state(state)?.encounter_events.get(id).is_some())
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
    let row = borrow_state(state)?.encounter_events.described(id);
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
