//! INFERRED Retail/Forever combat-log history model.
//!
//! It preserves the temporary fixture's Lua-visible traversal, settings state and return shapes.
//! Host code supplies history explicitly; the simulator invents no combat events.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set,
    val_to_string,
};
use crate::lua_bridge::TableBuilder;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::api::LuaApiMut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

mod filters;
use filters::EventFilter;

#[derive(Clone, Debug, PartialEq)]
pub enum CombatLogValue {
    Nil,
    Boolean(bool),
    Number(f64),
    String(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct CombatLogEntry {
    pub values: Vec<CombatLogValue>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CombatLogMessage {
    pub text: String,
    pub color: [f64; 3],
    pub newest: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CombatLogHistory {
    pub entries: Vec<CombatLogEntry>,
    pub current_index: Option<usize>,
    pub current_entry: i64,
    pub retention_time: f64,
    pub filtered_events_enabled: bool,
    pub filter_settings: Option<Val>,
    pub message_limit: i64,
    pub created_messages: std::collections::VecDeque<CombatLogMessage>,
}

impl Default for CombatLogHistory {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            current_index: None,
            current_entry: 0,
            retention_time: 300.0,
            filtered_events_enabled: false,
            filter_settings: None,
            message_limit: 300,
            created_messages: std::collections::VecDeque::new(),
        }
    }
}

impl CombatLogHistory {
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    fn current_entry_values(&self) -> Option<&[CombatLogValue]> {
        self.entries
            .get(self.current_index?)
            .map(|entry| entry.values.as_slice())
    }

    fn seek_backward(&mut self, end: usize, skip: usize, filters: &[EventFilter]) -> bool {
        self.current_index = self.entries[..end]
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, entry)| filters::matches_entry(filters, &entry.values))
            .nth(skip)
            .map(|(index, _)| index);
        self.current_index.is_some()
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.current_index = None;
        self.current_entry = 0;
    }
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return Ok(());
    }
    register_state_table(state)?;
    register_combat_log_namespace(state)?;
    register_secure_namespace(state)?;
    register_internal_namespace(state)?;
    register_history_commands(state)?;
    register_lua_helpers(state)
}

fn register_combat_log_namespace(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_CombatLog")?;
    table_set_rust_fn_static(state, namespace, "GetEntryCount", entry_count)?;
    table_set_rust_fn_static(state, namespace, "GetCurrentEntryInfo", current_entry_index)?;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
        table_set_rust_fn_static(state, namespace, "GetCurrentEventInfo", current_event_info)?;
    }
    table_set_rust_fn_static(
        state,
        namespace,
        "ShouldShowCurrentEntry",
        should_show_current_entry,
    )?;
    table_set_rust_fn_static(state, namespace, "GetEntryRetentionTime", retention_time)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "AreFilteredEventsEnabled",
        filtered_events_enabled,
    )?;
    register_settings_writers(state, namespace)
}

fn register_settings_writers(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetMessageLimit", message_limit)?;
    table_set_rust_fn_static(state, namespace, "SetMessageLimit", set_message_limit)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetEntryRetentionTime",
        set_retention_time,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetFilteredEventsEnabled",
        set_filtered_events_enabled,
    )
}

fn secure_namespace(
    state: &mut LuaState,
) -> LuaResult<rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>> {
    // Retail publishes SecureOnly methods inside __secureenv; Forever uses its global namespace.
    if crate::client_profile::is_active_retail_12_1_5() {
        super::ensure_secure_namespace(state, "C_CombatLogSecure")
    } else {
        super::ensure_namespace(state, "C_CombatLogSecure")
    }
}

// Both pinned CombatLogSecureDocumentation.lua files declare these members at
// lines 21, 36, 45, 54, 70, 86 and 102. Filter writers live in c_combat_log.rs.
fn register_secure_namespace(state: &mut LuaState) -> LuaResult<()> {
    let namespace = secure_namespace(state)?;
    let members: &[(&str, rilua::RustFn)] = &[
        ("GetEntryCount", |s| call_secure(s, secure_entry_count)),
        ("GetCurrentEntryInfo", |s| {
            call_secure(s, current_entry_info)
        }),
        ("GetCurrentEventInfo", |s| {
            call_secure(s, current_event_info)
        }),
        ("ShouldShowCurrentEntry", |s| {
            call_secure(s, should_show_secure_entry)
        }),
        ("SeekToNewestEntry", |s| call_secure(s, seek_newest)),
        ("CreateCombatLogMessage", |s| {
            call_secure(s, create_combat_log_message)
        }),
        ("SeekToPreviousEntry", |s| call_secure(s, seek_previous)),
    ];
    for &(name, handler) in members {
        table_set_rust_fn_static(state, namespace, name, handler)?;
    }
    Ok(())
}

fn call_secure(state: &mut LuaState, handler: rilua::RustFn) -> LuaResult<u32> {
    // INFERRED (R88h206): enforce the restrictions before reading arguments.
    if crate::client_profile::is_active_retail_12_1_5()
        && crate::lua_api::globals::real::protected_globals::refuse_tainted_caller(state)?
    {
        return Ok(0);
    }
    handler(state)
}

fn register_internal_namespace(state: &mut LuaState) -> LuaResult<()> {
    // CombatLogInternalDocumentation.lua (identical Retail/Forever/PTR pins):
    // C_CombatLogInternal.GetCurrentEventInfo, Environment = "All".
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_CombatLogInternal")?;
    table_set_rust_fn_static(state, namespace, "GetCurrentEventInfo", current_event_info)
}

fn register_state_table(state: &mut LuaState) -> LuaResult<()> {
    // Simulator compatibility table formerly created by the Lua bootstrap in
    // workarounds/temporary/combat_log_state.rs. Only filterSettings is
    // meaningful on Retail/Forever; the slot starts absent (nil) and
    // apply_filter_settings writes the supplied value by identity. Forever
    // aliases the same table on the secure namespace (base behavior); the
    // Retail secure table is left untouched (native presence UNKNOWN).
    let shared = create_table(state);
    table_set(state, shared, "filterSettings", Val::Nil);
    let public = super::ensure_namespace(state, "C_CombatLog")?;
    table_set(state, Val::Table(public), "_state", shared);
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        let secure = super::ensure_namespace(state, "C_CombatLogSecure")?;
        table_set(state, Val::Table(secure), "_state", shared);
    }
    Ok(())
}

fn register_history_commands(state: &mut LuaState) -> LuaResult<()> {
    // Retail and Forever CombatLogDocumentation.lua:11,31,78.
    let ns = super::ensure_namespace(state, "C_CombatLog")?;
    table_set_rust_fn_static(state, ns, "ClearEntries", clear_entries)?;
    table_set_rust_fn_static(state, ns, "ApplyFilterSettings", apply_filter_settings)?;
    table_set_rust_fn_static(state, ns, "RefilterEntries", refilter_entries)
}

fn register_lua_helpers(state: &mut LuaState) -> LuaResult<()> {
    LuaApiMut::register_function(
        state,
        "__wow_combat_log_set_current_entry",
        set_current_entry,
    )?;
    LuaApiMut::register_function(state, "__wow_combat_log_advance_entry", advance_entry)?;
    Ok(())
}

fn entry_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.combat_log_history.entry_count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn secure_entry_count(state: &mut LuaState) -> LuaResult<u32> {
    if !crate::client_profile::is_active_retail_12_1_5() || ignore_filter(state)? {
        return entry_count(state);
    }
    // R88h206: when the filter list is usable, native counts matching records.
    let namespace = secure_namespace(state)?;
    let filters = filters::read_filters(state, namespace)?;
    let count = borrow_state(state)?
        .combat_log_history
        .entries
        .iter()
        .filter(|entry| filters::matches_entry(&filters, &entry.values))
        .count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn current_entry_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = borrow_state(state)?.combat_log_history.current_entry;
    state.push(Val::Num(index as f64));
    Ok(1)
}

fn current_entry_info(state: &mut LuaState) -> LuaResult<u32> {
    // R88h169: Retail returns no values when the current entry pointer is absent.
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
        let has_entry = borrow_state(state)?
            .combat_log_history
            .current_entry_values()
            .is_some();
        if !has_entry {
            return Ok(0);
        }
    }
    current_event_info(state)
}

fn current_event_info(state: &mut LuaState) -> LuaResult<u32> {
    let values = borrow_state(state)?
        .combat_log_history
        .current_entry_values()
        .map(<[_]>::to_vec);
    let Some(values) = values else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let count = values.len() as u32;
    for value in values {
        push_value(state, value);
    }
    Ok(count)
}

fn push_value(state: &mut LuaState, value: CombatLogValue) {
    let value = match value {
        CombatLogValue::Nil => Val::Nil,
        CombatLogValue::Boolean(value) => Val::Bool(value),
        CombatLogValue::Number(value) => Val::Num(value),
        CombatLogValue::String(value) => create_string(state, &value),
    };
    state.push(value);
}

fn should_show_current_entry(state: &mut LuaState) -> LuaResult<u32> {
    let namespace = super::ensure_namespace(state, "C_CombatLog")?;
    let filters = filters::read_filters(state, namespace)?;
    push_entry_visibility(state, &filters)
}

fn should_show_secure_entry(state: &mut LuaState) -> LuaResult<u32> {
    let namespace = secure_namespace(state)?;
    let filters = filters::read_filters(state, namespace)?;
    push_entry_visibility(state, &filters)
}

fn push_entry_visibility(state: &mut LuaState, filters: &[EventFilter]) -> LuaResult<u32> {
    let visible = borrow_state(state)?
        .combat_log_history
        .current_entry_values()
        .is_some_and(|entry| filters::matches_entry(filters, entry));
    state.push(Val::Bool(visible));
    Ok(1)
}

fn seek_newest(state: &mut LuaState) -> LuaResult<u32> {
    let end = borrow_state(state)?.combat_log_history.entry_count();
    seek_backward(state, end, 0)
}

fn seek_previous(state: &mut LuaState) -> LuaResult<u32> {
    let current = borrow_state(state)?.combat_log_history.current_index;
    match (current, crate::client_profile::is_active_retail_12_1_5()) {
        // VERIFIED (R88h206, Retail): include the current index and select the
        // second eligible record, even if the current record is not eligible.
        (Some(index), true) => seek_backward(state, index + 1, 1),
        (Some(index), false) => seek_backward(state, index, 0),
        (None, _) => seek_backward(state, 0, 0),
    }
}

fn ignore_filter(state: &LuaState) -> LuaResult<bool> {
    Ok(Option::<bool>::from_stack(state, 1)?.unwrap_or(false))
}

fn seek_backward(state: &mut LuaState, end: usize, skip: usize) -> LuaResult<u32> {
    let filters = if ignore_filter(state)? {
        Vec::new()
    } else {
        let namespace = secure_namespace(state)?;
        filters::read_filters(state, namespace)?
    };
    let success = borrow_state_mut(state)?
        .combat_log_history
        .seek_backward(end, skip, &filters);
    state.push(Val::Bool(success));
    Ok(1)
}

fn retention_time(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.combat_log_history.retention_time;
    state.push(Val::Num(value));
    Ok(1)
}

fn filtered_events_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .combat_log_history
        .filtered_events_enabled;
    state.push(Val::Bool(value));
    Ok(1)
}

fn message_limit(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.combat_log_history.message_limit;
    state.push(Val::Num(value as f64));
    Ok(1)
}

fn clear_entries(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.combat_log_history.clear();
    dispatch_event_now(state, "COMBAT_LOG_ENTRIES_CLEARED", &[])?;
    Ok(0)
}

fn set_current_entry(state: &mut LuaState) -> LuaResult<u32> {
    let value = i64::from_stack(state, 1)?.max(0);
    borrow_state_mut(state)?.combat_log_history.current_entry = value;
    Ok(0)
}

fn advance_entry(state: &mut LuaState) -> LuaResult<u32> {
    let step = i64::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.combat_log_history.current_entry = sim
        .combat_log_history
        .current_entry
        .saturating_add(step)
        .max(0);
    drop(sim);
    state.push(Val::Bool(true));
    Ok(1)
}

fn set_retention_time(state: &mut LuaState) -> LuaResult<u32> {
    let value = f64::from_stack(state, 1)?;
    borrow_state_mut(state)?.combat_log_history.retention_time = value;
    Ok(0)
}

fn set_filtered_events_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let value = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .combat_log_history
        .filtered_events_enabled = value;
    Ok(0)
}

fn set_message_limit(state: &mut LuaState) -> LuaResult<u32> {
    let value = i64::from_stack(state, 1)?;
    borrow_state_mut(state)?.combat_log_history.message_limit = value;
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "COMBAT_LOG_MESSAGE_LIMIT_CHANGED",
        &[Val::Num(value as f64)],
    )?;
    Ok(0)
}

fn create_combat_log_message(state: &mut LuaState) -> LuaResult<u32> {
    let order = i32::from_stack(state, 5)?;
    let message = read_combat_log_message(state, order)?;
    let mut sim = borrow_state_mut(state)?;
    let messages = &mut sim.combat_log_history.created_messages;
    if message.newest {
        messages.push_front(message);
    } else {
        messages.push_back(message);
    }
    drop(sim);
    let args = [1, 2, 3, 4, 5].map(|index| crate::lua_bridge::stack_val(state, index));
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "COMBAT_LOG_MESSAGE",
        &args,
    )?;
    Ok(0)
}

fn read_combat_log_message(state: &LuaState, order: i32) -> LuaResult<CombatLogMessage> {
    // CombatLogSharedDocumentation.lua:13–14 (both pinned profiles).
    let newest = match order {
        0 => true,
        1 => false,
        _ => {
            return Err(runtime_error(
                "CreateCombatLogMessage: invalid message order",
            ));
        }
    };
    Ok(CombatLogMessage {
        text: String::from_stack(state, 1)?,
        color: [
            f64::from_stack(state, 2)?,
            f64::from_stack(state, 3)?,
            f64::from_stack(state, 4)?,
        ],
        newest,
    })
}

fn apply_filter_settings(state: &mut LuaState) -> LuaResult<u32> {
    let settings = Val::from_stack(state, 1)?;
    let namespace = super::ensure_namespace(state, "C_CombatLog")?;
    let history = table_get(state, Val::Table(namespace), "_state");
    // Keep the opaque settings rooted in Lua while the model retains the handle.
    table_set(state, history, "filterSettings", settings);
    borrow_state_mut(state)?.combat_log_history.filter_settings = Some(settings);
    dispatch_event_now(state, "COMBAT_LOG_APPLY_FILTER_SETTINGS", &[settings])?;
    Ok(0)
}

fn refilter_entries(state: &mut LuaState) -> LuaResult<u32> {
    // The original processor replays the retained records through the current filters.
    dispatch_event_now(state, "COMBAT_LOG_REFILTER_ENTRIES", &[])?;
    Ok(0)
}

/// `A_Admin.SetCombatLogEntries(entries)`: replace the host-supplied history.
/// Each entry is an array of the values `GetCurrentEventInfo` returns, oldest
/// first. Only boolean, number and string values are accepted.
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetCombatLogEntries", set_combat_log_entries)
}

fn set_combat_log_entries(state: &mut LuaState) -> LuaResult<u32> {
    let rows = read_admin_array(state, crate::lua_bridge::stack_val(state, 1), "entries")?;
    let mut entries = Vec::with_capacity(rows.len());
    for (index, row) in rows.into_iter().enumerate() {
        let label = format!("entries[{}]", index + 1);
        let values = read_admin_array(state, row, &label)?
            .into_iter()
            .map(|value| admin_value(state, value, &label))
            .collect::<LuaResult<Vec<_>>>()?;
        entries.push(CombatLogEntry { values });
    }
    let mut sim = borrow_state_mut(state)?;
    sim.combat_log_history.current_index = entries.len().checked_sub(1);
    sim.combat_log_history.entries = entries;
    Ok(0)
}

fn read_admin_array(state: &LuaState, value: Val, label: &str) -> LuaResult<Vec<Val>> {
    let error = || {
        runtime_error(format!(
            "A_Admin.SetCombatLogEntries: {label} must be an array"
        ))
    };
    let Val::Table(reference) = value else {
        return Err(error());
    };
    let table = state.gc.tables.get(reference).ok_or_else(error)?;
    let len = table.len(&state.gc.string_arena);
    Ok((1..=len).map(|index| table.get_int(index as i64)).collect())
}

fn admin_value(state: &LuaState, value: Val, label: &str) -> LuaResult<CombatLogValue> {
    match value {
        Val::Bool(value) => Ok(CombatLogValue::Boolean(value)),
        Val::Num(value) if value.is_finite() => Ok(CombatLogValue::Number(value)),
        Val::Str(_) => Ok(CombatLogValue::String(
            val_to_string(state, value).unwrap_or_default(),
        )),
        _ => Err(runtime_error(format!(
            "A_Admin.SetCombatLogEntries: {label} values must be booleans, finite numbers or strings"
        ))),
    }
}
