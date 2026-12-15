//! C_EditMode cache and account-layout model (Retail, PTR, Forever, Mists).
//!
//! Native shape: clean-room answers for lane retire-workarounds-100
//! (handoff/retire-workarounds-100/cleanroom-answer.md). Cache loading is
//! host-side only; there is no native `__LoadCache` Lua API.

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get_static, val_to_string,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr",
    feature = "client-mists"
))]
mod additions;
#[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr",
    feature = "client-mists"
))]
mod share_codec;

// VERIFIED: Retail and Forever generated docs declare Account=1 in EditModeLayoutType.
const ACCOUNT_LAYOUT_TYPE: f64 = 1.0;
// EditModeManagerConstantsDocumentation.lua: Retail 490, Forever 518.
const PRESET_LAYOUT_TYPE: f64 = 0.0;

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    any(
        feature = "client-retail",
        feature = "client-wowforever",
        feature = "client-ptr",
        feature = "client-mists"
    ),
    derive(serde::Serialize, serde::Deserialize)
)]
enum EditModeKey {
    Number(f64),
    String(String),
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    any(
        feature = "client-retail",
        feature = "client-wowforever",
        feature = "client-ptr",
        feature = "client-mists"
    ),
    derive(serde::Serialize, serde::Deserialize)
)]
enum EditModeValue {
    Nil,
    Boolean(bool),
    Number(f64),
    String(String),
    Table(Vec<(EditModeKey, EditModeValue)>),
}

impl Default for EditModeValue {
    fn default() -> Self {
        Self::Nil
    }
}

#[derive(Clone, Default)]
pub(crate) struct EditModeCacheState {
    layouts: Vec<EditModeValue>,
    active_layout: EditModeValue,
    account_settings: Option<Vec<EditModeValue>>,
    character_slots: [f64; 5],
    active_spec_index: f64,
    preset_count: f64,
}

impl EditModeCacheState {
    /// VERIFIED (Q7): unset active layout is 0.
    fn initial_active_layout(&self) -> EditModeValue {
        if self.active_layout == EditModeValue::Nil {
            EditModeValue::Number(0.0)
        } else {
            self.active_layout.clone()
        }
    }

    fn account_settings(&mut self, defaults: Vec<EditModeValue>) -> Vec<EditModeValue> {
        self.account_settings.get_or_insert(defaults).clone()
    }

    /// VERIFIED (Q10): slot `spec_idx` wins; `spec_idx == 4` or a `-1` slot
    /// writes all five; otherwise only slot `spec_idx` (and `-1` slots).
    pub(crate) fn set_active_layout(&mut self, index: f64) {
        if !valid_combined_index(index, self.layouts.len(), self.preset_count()) {
            return;
        }
        self.active_layout = EditModeValue::Number(index);
        let spec = self.spec_slot();
        for (slot, value) in self.character_slots.iter_mut().enumerate() {
            if spec == 4 || slot == spec || *value == -1.0 {
                *value = index;
            }
        }
    }

    fn preset_count(&self) -> f64 {
        if self.preset_count > 0.0 {
            self.preset_count
        } else {
            2.0
        }
    }

    fn spec_slot(&self) -> usize {
        // VERIFIED (Q3): no spec falls back to slot 4. Valid specs are 0..=4.
        if self.active_spec_index >= 0.0
            && self.active_spec_index <= 4.0
            && self.active_spec_index.fract() == 0.0
        {
            self.active_spec_index as usize
        } else {
            4
        }
    }

    /// VERIFIED (Q3): missing/`-1` slot reads active 0; a slot `>= 2` whose
    /// custom index exceeds the saved count resets to 0.
    fn refresh_active_layout(&mut self) {
        let slot = self.spec_slot();
        let value = self.character_slots[slot];
        let presets = self.preset_count();
        let active = if value < 0.0 {
            0.0
        } else if value >= presets && value - presets > self.layouts.len() as f64 {
            self.character_slots[slot] = 0.0;
            0.0
        } else {
            value
        };
        self.active_layout = EditModeValue::Number(active);
    }
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_EditMode")?;
    register_cache_methods(state, namespace)?;
    Ok(())
}

fn register_cache_methods(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetAccountSettings", get_account_settings)?;
    table_set_rust_fn_static(state, namespace, "GetLayouts", get_layouts)?;
    table_set_rust_fn_static(state, namespace, "SaveLayouts", save_layouts)?;
    #[cfg(any(
        feature = "client-retail",
        feature = "client-wowforever",
        feature = "client-ptr",
        feature = "client-mists"
    ))]
    additions::register(state, namespace)?;
    #[cfg(any(
        feature = "client-retail",
        feature = "client-wowforever",
        feature = "client-ptr",
        feature = "client-mists"
    ))]
    share_codec::register(state, namespace)?;
    table_set_rust_fn_static(state, namespace, "SetActiveLayout", set_active_layout)?;
    table_set_rust_fn_static(state, namespace, "SetAccountSetting", set_account_setting)?;
    // VERIFIED (Q8): exists on Retail, PTR, Forever, Mists. No-op model;
    // native side-effects beyond callability are UNKNOWN.
    table_set_rust_fn_static(state, namespace, "OnEditModeExit", on_edit_mode_exit)?;
    // Retail EditModeManagerDocumentation.lua:60; Forever:69.
    table_set_rust_fn_static(state, namespace, "IsValidLayoutName", is_valid_layout_name)
}

fn is_valid_layout_name(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let Val::Str(_) = value else {
        return Err(rilua::runtime_error("IsValidLayoutName requires a string"));
    };
    let name = val_to_string(state, value)
        .ok_or_else(|| rilua::runtime_error("IsValidLayoutName requires UTF-8"))?;
    // INFERRED: names are plain, non-empty single-line labels, not text markup.
    let valid =
        !name.trim().is_empty() && !name.chars().any(char::is_control) && !name.contains('|');
    state.push(Val::Bool(valid));
    Ok(1)
}

fn on_edit_mode_exit(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn get_account_settings(state: &mut LuaState) -> LuaResult<u32> {
    let defaults = build_default_account_settings(state);
    let settings = {
        let mut sim = borrow_state_mut(state)?;
        sim.edit_mode_cache.account_settings(defaults)
    };
    let value = value_to_lua(state, &EditModeValue::array(settings))?;
    state.push(value);
    Ok(1)
}

fn get_layouts(state: &mut LuaState) -> LuaResult<u32> {
    let value = build_layout_info(state)?;
    state.push(value);
    Ok(1)
}

fn build_layout_info(state: &mut LuaState) -> LuaResult<Val> {
    let model = borrow_state(state)?.edit_mode_cache.clone();
    let active_layout = model.initial_active_layout();
    let layouts = EditModeValue::array(model.layouts);
    let result = EditModeValue::object([("layouts", layouts), ("activeLayout", active_layout)]);
    value_to_lua(state, &result)
}

fn save_layouts(state: &mut LuaState) -> LuaResult<u32> {
    let input = stack_val(state, 1);
    if !matches!(input, Val::Table(_)) {
        // VERIFIED (Q10): wrong argument type raises.
        return Err(rilua::runtime_error(
            "SaveLayouts requires an EditModeLayouts table",
        ));
    }
    let input = copy_lua_value(state, input)?;
    borrow_state_mut(state)?.edit_mode_cache.save_layouts(input);
    Ok(0)
}

fn set_active_layout(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (Q10): wrong type raises; out-of-range is a silent no-op.
    let Val::Num(index) = stack_val(state, 1) else {
        return Err(rilua::runtime_error("SetActiveLayout requires a number"));
    };
    borrow_state_mut(state)?
        .edit_mode_cache
        .set_active_layout(index);
    Ok(0)
}

fn set_account_setting(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (Q10): wrong type raises. INFERRED: unknown setting creates.
    let setting = stack_val(state, 1);
    let value = stack_val(state, 2);
    if !matches!(setting, Val::Num(_)) || !matches!(value, Val::Num(_)) {
        return Err(rilua::runtime_error(
            "SetAccountSetting requires a setting id and a numeric value",
        ));
    }
    let incoming = setting_record_value(state, setting, value)?;
    let defaults = build_default_account_settings(state);
    let mut sim = borrow_state_mut(state)?;
    let model = &mut sim.edit_mode_cache;
    let mut settings = model.account_settings(defaults);
    replace_or_append_setting(&mut settings, incoming);
    sort_account_settings(&mut settings);
    model.account_settings = Some(settings);
    Ok(0)
}

/// Host-side cache entry point (VERIFIED Q1: no native Lua `__LoadCache`).
/// Account first (defaults seeded, cache overwrites), then character slots
/// select the active layout. Returns true when declared layouts are missing.
pub fn load_caches(
    state: &mut LuaState,
    account_cache: Option<&str>,
    character_cache: Option<&str>,
    active_spec_index: f64,
) -> bool {
    let account = decode_account_cache(account_cache);
    let layouts = account.layouts.clone();
    let presets = preset_count_for(state);
    let mut sim = match borrow_state_mut(state) {
        Ok(sim) => sim,
        Err(_) => return false,
    };
    let model = &mut sim.edit_mode_cache;
    model.layouts = layouts;
    model.account_settings = Some(merge_account_settings(account.settings));
    model.character_slots = parse_character_slots(character_cache);
    model.active_spec_index = active_spec_index;
    model.preset_count = presets;
    model.refresh_active_layout();
    account.missing_layouts
}

fn merge_account_settings(supplied: Vec<EditModeValue>) -> Vec<EditModeValue> {
    let mut merged = build_default_account_settings_values();
    for setting in supplied {
        replace_or_append_setting(&mut merged, setting);
    }
    sort_account_settings(&mut merged);
    merged
}

/// Exactly five slots, no count token (VERIFIED Q3). Missing slots read 0.
fn parse_character_slots(text: Option<&str>) -> [f64; 5] {
    let mut slots = [0.0; 5];
    let Some(text) = text else {
        return slots;
    };
    for (slot, token) in text.split_whitespace().take(5).enumerate() {
        slots[slot] = token.parse().unwrap_or(0.0);
    }
    slots
}

impl EditModeValue {
    fn array(values: Vec<Self>) -> Self {
        Self::Table(
            values
                .into_iter()
                .enumerate()
                .map(|(index, value)| (EditModeKey::Number((index + 1) as f64), value))
                .collect(),
        )
    }

    fn object<const N: usize>(fields: [(&str, Self); N]) -> Self {
        Self::Table(
            fields
                .into_iter()
                .map(|(key, value)| (EditModeKey::String(key.to_owned()), value))
                .collect(),
        )
    }

    fn field(&self, name: &str) -> Option<&Self> {
        let Self::Table(entries) = self else {
            return None;
        };
        entries.iter().find_map(|(key, value)| match key {
            EditModeKey::String(key) if key == name => Some(value),
            _ => None,
        })
    }

    fn number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            _ => None,
        }
    }
}

fn setting_record(setting: f64, value: f64) -> EditModeValue {
    EditModeValue::object([
        ("setting", EditModeValue::Number(setting)),
        ("value", EditModeValue::Number(value)),
    ])
}

fn setting_record_value(
    state: &mut LuaState,
    setting: Val,
    value: Val,
) -> LuaResult<EditModeValue> {
    Ok(EditModeValue::object([
        ("setting", copy_lua_value(state, setting)?),
        ("value", copy_lua_value(state, value)?),
    ]))
}

fn replace_or_append_setting(settings: &mut Vec<EditModeValue>, incoming: EditModeValue) {
    let Some(setting) = incoming.field("setting") else {
        settings.push(incoming);
        return;
    };
    if let Some(existing) = settings
        .iter_mut()
        .find(|row| row.field("setting") == Some(setting))
    {
        *existing = incoming;
    } else {
        settings.push(incoming);
    }
}

fn sort_account_settings(settings: &mut [EditModeValue]) {
    settings.sort_by(|left, right| {
        left.field("setting")
            .and_then(EditModeValue::number)
            .unwrap_or(f64::NAN)
            .total_cmp(
                &right
                    .field("setting")
                    .and_then(EditModeValue::number)
                    .unwrap_or(f64::NAN),
            )
    });
}

fn build_default_account_settings(state: &mut LuaState) -> Vec<EditModeValue> {
    let ids = enum_numeric_values(state, "EditModeAccountSetting");
    build_default_account_settings_for(&ids)
}

/// VERIFIED (Q5, 70688 seed): non-zero defaults are exactly ids
/// {1:100, 2:1, 22:1, 28:1, 30:1, 31:1, 32:1}; every other id is 0.
/// Ids come from shipped `Enum.EditModeAccountSetting` (sequential), so
/// 1=GridSpacing, 2=SettingsExpanded, 22=EnableSnap,
/// 28=ShowPersonalResourceDisplay, 30=ShowEncounterEvents,
/// 31=ShowDamageMeter, 32=ShowExternalDefensives. Name mapping itself
/// is INFERRED; the id set is VERIFIED. Per-profile seeds beyond 70688
/// are UNKNOWN and recorded in the spec.
fn build_default_account_settings_for(ids: &[f64]) -> Vec<EditModeValue> {
    ids.iter()
        .map(|&setting| setting_record(setting, default_setting_value(setting)))
        .collect()
}

fn build_default_account_settings_values() -> Vec<EditModeValue> {
    let ids: Vec<f64> = (0..=35).map(f64::from).collect();
    build_default_account_settings_for(&ids)
}

fn enum_numeric_values(state: &mut LuaState, name: &'static str) -> Vec<f64> {
    let enum_namespace = crate::c_api::global_val(state, "Enum");
    let enum_table = table_get_static(state, enum_namespace, name);
    let Val::Table(table_ref) = enum_table else {
        return Vec::new();
    };
    let Some(table) = state.gc.tables.get(table_ref) else {
        return Vec::new();
    };
    let mut values: Vec<f64> = table
        .hash_entries()
        .into_iter()
        .filter_map(|(_, value)| match value {
            Val::Num(number) => Some(number),
            _ => None,
        })
        .collect();
    values.sort_by(f64::total_cmp);
    values
}

fn enum_field_number(
    state: &mut LuaState,
    enum_name: &'static str,
    field_name: &'static str,
) -> Option<f64> {
    let enum_namespace = crate::c_api::global_val(state, "Enum");
    let enum_table = table_get_static(state, enum_namespace, enum_name);
    table_get_static(state, enum_table, field_name).as_number()
}

fn default_setting_value(setting: f64) -> f64 {
    match setting {
        1.0 => 100.0,
        2.0 | 22.0 | 28.0 | 30.0 | 31.0 | 32.0 => 1.0,
        _ => 0.0,
    }
}

fn valid_combined_index(index: f64, custom_count: usize, presets: f64) -> bool {
    // SetActiveLayout receives the manager's 1-based combined Lua index
    // (presets followed by saved layouts), so the last saved layout is
    // presets + custom_count. Character-cache values are a separate
    // 0-based domain handled by refresh_active_layout (VERIFIED Q3).
    // presets = 2 on 70688 is INFERRED (Q4; Meta.NumValues is UNKNOWN per
    // build and read from shipped declarations when present).
    index >= 0.0 && index.fract() == 0.0 && index <= presets + custom_count as f64
}

fn preset_count_for(state: &mut LuaState) -> f64 {
    enum_field_number(state, "EditModePresetLayoutsMeta", "NumValues").unwrap_or(2.0)
}

fn copy_lua_value(state: &mut LuaState, value: Val) -> LuaResult<EditModeValue> {
    match value {
        Val::Nil => Ok(EditModeValue::Nil),
        Val::Bool(value) => Ok(EditModeValue::Boolean(value)),
        Val::Num(value) => Ok(EditModeValue::Number(value)),
        Val::Str(_) => Ok(EditModeValue::String(
            val_to_string(state, value).unwrap_or_default(),
        )),
        Val::Table(table_ref) => copy_lua_table(state, table_ref),
        _ => Err(rilua::runtime_error(
            "C_EditMode layout values must be tables, strings, numbers, booleans, or nil",
        )),
    }
}

fn copy_lua_table(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<EditModeValue> {
    use rilua::table_security::{TableAccess, check_table_access};
    check_table_access(state, table_ref, None, TableAccess::Index)?;
    let table = state
        .gc
        .tables
        .get(table_ref)
        .ok_or_else(|| rilua::runtime_error("table has been collected"))?;
    let array = table.array_slice().to_vec();
    let hash = table.hash_entries();
    let mut entries = Vec::new();
    for (index, value) in array.into_iter().enumerate() {
        if value != Val::Nil {
            entries.push((
                EditModeKey::Number((index + 1) as f64),
                copy_lua_value(state, value)?,
            ));
        }
    }
    for (key, value) in hash {
        let key = copy_lua_key(state, key)?;
        entries.push((key, copy_lua_value(state, value)?));
    }
    Ok(EditModeValue::Table(entries))
}

fn copy_lua_key(state: &LuaState, key: Val) -> LuaResult<EditModeKey> {
    match key {
        Val::Num(value) => Ok(EditModeKey::Number(value)),
        Val::Str(_) => val_to_string(state, key)
            .map(EditModeKey::String)
            .ok_or_else(|| rilua::runtime_error("C_EditMode layout key is not a string")),
        _ => Err(rilua::runtime_error(
            "C_EditMode layout keys must be strings or numbers",
        )),
    }
}

fn value_to_lua(state: &mut LuaState, value: &EditModeValue) -> LuaResult<Val> {
    match value {
        EditModeValue::Nil => Ok(Val::Nil),
        EditModeValue::Boolean(value) => Ok(Val::Bool(*value)),
        EditModeValue::Number(value) => Ok(Val::Num(*value)),
        EditModeValue::String(value) => Ok(create_string(state, value)),
        EditModeValue::Table(entries) => table_to_lua(state, entries),
    }
}

fn table_to_lua(state: &mut LuaState, entries: &[(EditModeKey, EditModeValue)]) -> LuaResult<Val> {
    let table = create_table(state);
    state.push(table);
    let Val::Table(table_ref) = table else {
        unreachable!()
    };
    let handle = rilua::Table::from_gc_ref(table_ref);
    for (key, value) in entries {
        let key = key_to_lua(state, key)?;
        let value = value_to_lua(state, value)?;
        handle.raw_set(state, key, value)?;
    }
    Ok(state.pop())
}

fn key_to_lua(state: &mut LuaState, key: &EditModeKey) -> LuaResult<Val> {
    match key {
        EditModeKey::Number(value) => Ok(Val::Num(*value)),
        EditModeKey::String(value) => Ok(create_string(state, value)),
    }
}

impl EditModeValue {
    fn from_table_field(value: &EditModeValue, field: &str) -> Option<EditModeValue> {
        value.field(field).cloned()
    }
}

impl EditModeCacheState {
    fn save_layouts(&mut self, save_info: EditModeValue) {
        let layouts = EditModeValue::from_table_field(&save_info, "layouts")
            .and_then(EditModeValue::table_values)
            .unwrap_or_default();
        let layouts = layouts
            .into_iter()
            .filter(|row| {
                row.field("layoutType").and_then(EditModeValue::number) != Some(PRESET_LAYOUT_TYPE)
            })
            .collect();
        let active = EditModeValue::from_table_field(&save_info, "activeLayout")
            .filter(|value| !matches!(value, EditModeValue::Nil | EditModeValue::Boolean(false)))
            .unwrap_or_else(|| self.initial_active_layout());
        self.layouts = layouts;
        self.active_layout = active;
    }
}

impl EditModeValue {
    fn table_values(self) -> Option<Vec<EditModeValue>> {
        let Self::Table(entries) = self else {
            return None;
        };
        let mut values: Vec<_> = entries
            .into_iter()
            .filter_map(|(key, value)| match key {
                EditModeKey::Number(index) if index >= 1.0 && index.fract() == 0.0 => {
                    Some((index, value))
                }
                _ => None,
            })
            .collect();
        values.sort_by(|left, right| left.0.total_cmp(&right.0));
        Some(values.into_iter().map(|(_, value)| value).collect())
    }
}

struct ParsedCache {
    layouts: Vec<EditModeValue>,
    settings: Vec<EditModeValue>,
    missing_layouts: bool,
}

/// VERIFIED (Q2): token0 is the version (abort if > 2); token1 is the
/// account setting count. Layouts follow until the NUL terminator.
/// Field names are INFERRED; token order is VERIFIED. The meaning of the
/// per-layout numeric field is UNKNOWN (recorded in the spec).
fn decode_account_cache(text: Option<&str>) -> ParsedCache {
    let Some(text) = text else {
        return empty_cache();
    };
    let text = text.replace('\0', "");
    let mut reader = CacheReader::new(&text);
    let Some(version) = reader.read_version() else {
        return empty_cache();
    };
    let Some(setting_count) = reader.read_count() else {
        return empty_cache();
    };
    let (settings, complete) = read_cached_account_settings(&mut reader, setting_count);
    if !complete {
        return ParsedCache {
            layouts: Vec::new(),
            settings,
            missing_layouts: true,
        };
    }
    if version > 2.0 {
        return empty_cache();
    }
    let (layouts, truncated) = read_all_layouts(&mut reader, version);
    ParsedCache {
        missing_layouts: truncated,
        layouts,
        settings,
    }
}

fn empty_cache() -> ParsedCache {
    ParsedCache {
        layouts: Vec::new(),
        settings: Vec::new(),
        missing_layouts: false,
    }
}

fn read_cached_account_settings(
    reader: &mut CacheReader<'_>,
    count: usize,
) -> (Vec<EditModeValue>, bool) {
    let mut settings = Vec::new();
    for setting in 0..count {
        let Some(value) = reader.read_number() else {
            return (settings, false);
        };
        settings.push(setting_record(setting as f64, value));
    }
    (settings, true)
}

struct CacheReader<'a> {
    bytes: &'a [u8],
    cursor: usize,
}

impl<'a> CacheReader<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            cursor: 0,
        }
    }

    fn skip_space(&mut self) {
        while self
            .bytes
            .get(self.cursor)
            .is_some_and(u8::is_ascii_whitespace)
        {
            self.cursor += 1;
        }
    }

    fn read_token(&mut self) -> Option<&'a str> {
        self.skip_space();
        let start = self.cursor;
        while self
            .bytes
            .get(self.cursor)
            .is_some_and(|byte| !byte.is_ascii_whitespace())
        {
            self.cursor += 1;
        }
        if start == self.cursor {
            return None;
        }
        std::str::from_utf8(&self.bytes[start..self.cursor]).ok()
    }

    fn read_number(&mut self) -> Option<f64> {
        self.read_token()?.parse().ok()
    }

    fn read_version(&mut self) -> Option<f64> {
        let value = self.read_number()?;
        (value >= 0.0 && value.fract() == 0.0).then_some(value)
    }

    fn read_count(&mut self) -> Option<usize> {
        let value = self.read_number()?;
        (value >= 0.0 && value.fract() == 0.0 && value <= usize::MAX as f64)
            .then_some(value as usize)
    }

    fn has_token(&mut self) -> bool {
        self.skip_space();
        self.cursor < self.bytes.len()
    }

    /// Legacy (version < 2): byte-counted name, length 1..=50 (VERIFIED Q2).
    fn read_counted_name(&mut self, byte_count: usize) -> Option<String> {
        if byte_count == 0 || byte_count > 50 {
            return None;
        }
        let separator = *self.bytes.get(self.cursor)?;
        if !separator.is_ascii_whitespace() {
            return None;
        }
        let start = self.cursor + 1;
        let end = start.checked_add(byte_count)?;
        if !self.bytes.get(end).is_some_and(u8::is_ascii_whitespace) {
            return None;
        }
        let name = std::str::from_utf8(self.bytes.get(start..end)?)
            .ok()?
            .to_owned();
        self.cursor = end;
        Some(name)
    }
}

fn read_all_layouts(reader: &mut CacheReader<'_>, version: f64) -> (Vec<EditModeValue>, bool) {
    let mut layouts = Vec::new();
    let mut truncated = false;
    while reader.has_token() {
        match read_layout(reader, version) {
            Some(layout) => layouts.push(layout),
            None => {
                truncated = true;
                break;
            }
        }
    }
    (layouts, truncated)
}

/// Header: `<numericField> <name> <systemCount>`. The numeric field meaning
/// is UNKNOWN (Q2); the loader keeps its low byte plus an optional second
/// int when that int is not -1. We keep the field as `layoutIndex` only
/// for the legacy form where it is the explicit index (INFERRED).
fn read_layout(reader: &mut CacheReader<'_>, version: f64) -> Option<EditModeValue> {
    let numeric = reader.read_number()?;
    if numeric.fract() != 0.0 {
        return None;
    }
    let (name, index) = if version < 2.0 {
        // Legacy: numeric is the name byte length.
        let name = reader.read_counted_name(numeric as usize)?;
        (name, None)
    } else {
        let name = reader.read_token()?.to_owned();
        (name, None)
    };
    let count = reader.read_count()?;
    let systems = read_layout_systems(reader, count, version)?;
    Some(build_layout(name, index, systems))
}

fn read_layout_systems(
    reader: &mut CacheReader<'_>,
    count: usize,
    version: f64,
) -> Option<Vec<EditModeValue>> {
    (0..count).map(|_| read_system(reader, version)).collect()
}

struct CachedSystem {
    system: f64,
    index: Option<f64>,
    default_position: f64,
    point: String,
    relative_point: String,
    relative_to: String,
    offset_x: f64,
    offset_y: f64,
    encoded_settings: String,
}

/// Token order (fixture-proven, matches the former shim): system,
/// systemIndex, isInDefaultPosition, point, relativePoint, relativeTo,
/// offsetX, offsetY, secondaryAnchor (discarded), settings string.
/// Q2 lists the same fields with INFERRED names; the isInDefault flag is
/// the third token (values 0/1 in every fixture row), not the point code.
fn read_system(reader: &mut CacheReader<'_>, version: f64) -> Option<EditModeValue> {
    let system = reader.read_number()?;
    let raw_index = reader.read_number()?;
    let default_position = reader.read_number()?;
    let point = frame_point(reader.read_number()?);
    let relative_point = frame_point(reader.read_number()?);
    let relative_to = reader.read_token()?.to_owned();
    if relative_to.parse::<f64>().is_ok() {
        return None;
    }
    let offset_x = reader.read_number()?;
    let offset_y = reader.read_number()?;
    reader.read_token()?;
    let encoded_settings = reader.read_token()?.to_owned();
    let index = adjust_system_index(raw_index, version);
    let hidden = is_status_tracking_hidden(system, default_position);
    Some(build_system_info(
        CachedSystem {
            system,
            index,
            default_position,
            point,
            relative_point,
            relative_to,
            offset_x,
            offset_y,
            encoded_settings,
        },
        hidden,
    ))
}

/// Singleton rows (index -1) read nil on version >= 2 caches and -1 on
/// legacy caches (former shim behaviour, fixture-proven). Other indices
/// are stored one-based (cache is zero-based).
fn adjust_system_index(raw: f64, version: f64) -> Option<f64> {
    if raw == -1.0 && version >= 2.0 {
        return None;
    }
    Some(if raw >= 0.0 { raw + 1.0 } else { raw })
}

fn is_status_tracking_hidden(system: f64, default_position: f64) -> bool {
    // INFERRED (former shim): StatusTrackingBar hidden when not in default
    // position. 15 is its index in shipped Enum.EditModeSystem order.
    system == 15.0 && default_position == 0.0
}

fn build_system_info(cached: CachedSystem, hidden: bool) -> EditModeValue {
    EditModeValue::object([
        ("system", EditModeValue::Number(cached.system)),
        (
            "systemIndex",
            cached
                .index
                .map_or(EditModeValue::Nil, EditModeValue::Number),
        ),
        ("hidden", EditModeValue::Boolean(hidden)),
        (
            "isInDefaultPosition",
            EditModeValue::Boolean(cached.default_position != 0.0),
        ),
        ("anchorInfo", build_anchor_info(&cached)),
        (
            "settings",
            EditModeValue::array(decode_setting_chunks(&cached.encoded_settings)),
        ),
    ])
}

fn build_anchor_info(cached: &CachedSystem) -> EditModeValue {
    EditModeValue::object([
        ("point", EditModeValue::String(cached.point.clone())),
        (
            "relativeTo",
            EditModeValue::String(cached.relative_to.clone()),
        ),
        (
            "relativePoint",
            EditModeValue::String(cached.relative_point.clone()),
        ),
        ("offsetX", EditModeValue::Number(cached.offset_x)),
        ("offsetY", EditModeValue::Number(cached.offset_y)),
    ])
}

fn build_layout(
    name: String,
    layout_index: Option<f64>,
    systems: Vec<EditModeValue>,
) -> EditModeValue {
    let mut fields = vec![
        (
            EditModeKey::String("layoutName".into()),
            EditModeValue::String(name),
        ),
        (
            EditModeKey::String("layoutType".into()),
            EditModeValue::Number(ACCOUNT_LAYOUT_TYPE),
        ),
        (
            EditModeKey::String("systems".into()),
            EditModeValue::array(systems),
        ),
    ];
    if let Some(index) = layout_index {
        fields.push((
            EditModeKey::String("layoutIndex".into()),
            EditModeValue::Number(index),
        ));
    }
    EditModeValue::Table(fields)
}

/// VERIFIED (Q2): each digit is byte - 35 (bytes 35..127). Values use
/// radix-93 positional digits, most significant first (value = value*93 +
/// chunk on a repeated setting). Pairs are (setting, value); setting ==
/// -1 means previous value += 90 * chunk (escape; interaction with the
/// positional accumulator is INFERRED).
fn decode_setting_chunks(encoded: &str) -> Vec<EditModeValue> {
    let bytes = encoded.as_bytes();
    let mut settings: Vec<(f64, f64)> = Vec::new();
    for pair in bytes.chunks_exact(2) {
        let setting = f64::from(pair[0]) - 35.0;
        let value_chunk = f64::from(pair[1]) - 35.0;
        if setting == -1.0 {
            if let Some((_, value)) = settings.last_mut() {
                *value += 90.0 * value_chunk;
            }
            continue;
        }
        match settings.last_mut() {
            Some((last_setting, value)) if *last_setting == setting => {
                *value = *value * 93.0 + value_chunk;
            }
            _ => settings.push((setting, value_chunk)),
        }
    }
    settings
        .into_iter()
        .map(|(setting, value)| setting_record(setting, value))
        .collect()
}

fn frame_point(value: f64) -> String {
    const POINTS: [&str; 9] = [
        "TOPLEFT",
        "TOP",
        "TOPRIGHT",
        "LEFT",
        "CENTER",
        "RIGHT",
        "BOTTOMLEFT",
        "BOTTOM",
        "BOTTOMRIGHT",
    ];
    if value.fract() == 0.0 && (0.0..POINTS.len() as f64).contains(&value) {
        POINTS[value as usize].to_owned()
    } else {
        "CENTER".to_owned()
    }
}
