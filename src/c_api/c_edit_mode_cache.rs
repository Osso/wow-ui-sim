//! C_EditMode cache and account-layout model (Retail, PTR, Forever,
//! Mists, Era and Anniversary; Wrath publishes no Edit Mode surface).
//!
//! Native shape: clean-room answers for lanes retire-workarounds-100
//! and -100b (handoff dirs). Cache loading is host-side only; there is
//! no native `__LoadCache` Lua API.

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get_static, val_to_string,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{HashMap, VecDeque};

mod additions;
mod share_codec;

// VERIFIED: Retail and Forever generated docs declare Account=1 in EditModeLayoutType.
const ACCOUNT_LAYOUT_TYPE: f64 = 1.0;
// EditModeManagerConstantsDocumentation.lua: Retail 490, Forever 518.
const PRESET_LAYOUT_TYPE: f64 = 0.0;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
enum EditModeKey {
    Number(f64),
    String(String),
}

#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
enum EditModeValue {
    Nil,
    Boolean(bool),
    Number(f64),
    String(String),
    Table(Vec<(EditModeKey, EditModeValue)>),
}

impl Clone for EditModeValue {
    fn clone(&self) -> Self {
        match self {
            Self::Nil => Self::Nil,
            Self::Boolean(value) => Self::Boolean(*value),
            Self::Number(value) => Self::Number(*value),
            Self::String(value) => Self::String(value.clone()),
            Self::Table(entries) => {
                #[cfg(test)]
                record_setting_work(entries.len());
                Self::Table(
                    entries
                        .iter()
                        .map(|(key, value)| (key.clone(), value.clone()))
                        .collect(),
                )
            }
        }
    }
}

impl Default for EditModeValue {
    fn default() -> Self {
        Self::Nil
    }
}

/// One saved account row with its Forever header spec byte (EM2: header
/// byte when type>=4, else 0). The byte stays attached to the row through
/// SaveLayouts and deletion shifting.
#[derive(Clone)]
struct LayoutRow {
    value: EditModeValue,
    spec_byte: f64,
}

#[derive(Clone)]
pub(crate) struct EditModeCacheState {
    layouts: Vec<LayoutRow>,
    pre_save_rows: Vec<LayoutRow>,
    active_layout: EditModeValue,
    account_settings: Option<Vec<EditModeValue>>,
    character_slots: [f64; 5],
    preset_count: f64,
    /// Forever manager +0x72 preferred fallback byte; static startup
    /// initializes it to 0 (C Q3 addendum). No host writer is modeled.
    forever_preferred_layout: u8,
    /// Global flag byte used only by GetEditModeDefaultLayout (Q8):
    /// 1 selects 2. Its writer is UNKNOWN (modeled 0).
    #[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
    forever_default_layout_flag: u8,
}

impl Default for EditModeCacheState {
    fn default() -> Self {
        Self {
            layouts: Vec::new(),
            pre_save_rows: Vec::new(),
            active_layout: EditModeValue::Nil,
            account_settings: None,
            character_slots: [0.0; 5],
            preset_count: 0.0,
            forever_preferred_layout: 0,
            #[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
            forever_default_layout_flag: 0,
        }
    }
}

/// Map the player's one-based spec index to the zero-based character-cache slot.
pub(crate) fn spec_slot_for(active_spec_index: i32) -> usize {
    let slot = active_spec_index.max(1) - 1;
    if slot <= 4 { slot as usize } else { 4 }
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

    /// VERIFIED (Q10): slot `spec_slot` wins; `spec_slot == 4` or a `-1`
    /// slot writes all five; otherwise only that slot (and `-1` slots).
    pub(crate) fn set_active_layout(&mut self, index: f64, rule_14: bool, spec_slot: usize) {
        if !self.accept_set_active(index, rule_14) {
            return;
        }
        self.active_layout = EditModeValue::Number(index);
        for (slot, value) in self.character_slots.iter_mut().enumerate() {
            if spec_slot == 4 || slot == spec_slot || *value == -1.0 {
                *value = index;
            }
        }
    }

    /// SetActiveLayout accepts the combined 1-based range
    /// `0..=presets + customCount` (the manager's prepended presets plus
    /// saved rows); equal-to-current is a no-op (VERIFIED Q10/EM2).
    /// The character-cache reset is a separate rule (see
    /// `retail_refreshed`/`forever_refreshed`).
    fn accept_set_active(&self, index: f64, rule_14: bool) -> bool {
        if index < 0.0 || index.fract() != 0.0 || index == self.current_active() {
            return false;
        }
        let custom = self.visible_layout_count(rule_14) as f64;
        // Base manager combined-list contract: presets + saved rows.
        // UNKNOWN: how native Forever customCount relates to this list.
        index <= self.preset_count() + custom
    }

    pub(super) fn visible_layout_count(&self, rule_14: bool) -> usize {
        self.layouts
            .iter()
            .filter(|row| rule_14 || row.value.layout_type() != Some(2.0))
            .count()
    }

    fn current_active(&self) -> f64 {
        self.initial_active_layout().number().unwrap_or(0.0)
    }

    fn preset_count(&self) -> f64 {
        if self.preset_count > 0.0 {
            self.preset_count
        } else if matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Ptr
                | crate::client_profile::ClientProfile::WowForever
        ) {
            3.0
        } else {
            2.0
        }
    }

    /// VERIFIED Q8: 2 when the global flag byte is 1, otherwise the
    /// manager's +0x72 byte. Writers for either input are UNKNOWN.
    #[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
    pub(crate) fn default_layout_number(&self) -> f64 {
        if self.forever_default_layout_flag == 1 {
            2.0
        } else {
            f64::from(self.forever_preferred_layout)
        }
    }

    /// Test-only Rust fixture seed for the two shared default-layout
    /// inputs; no Lua-visible setter or native host writer is modeled.
    #[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
    pub(crate) fn seed_default_layout_fixture(&mut self, preferred: u8, flag: u8) {
        self.forever_preferred_layout = preferred;
        self.forever_default_layout_flag = flag;
    }

    fn live_max_index(&self, rule_14: bool) -> f64 {
        self.preset_count() + self.visible_layout_count(rule_14) as f64
    }

    fn forever_row_missing(&self, value: f64, rule_14: bool) -> bool {
        let presets = self.preset_count();
        crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
            && value > presets
            && (value - presets - 1.0) as usize >= self.visible_layout_count(rule_14)
    }

    /// Validate a stored selection against the live visible combined list.
    /// Out-of-range values clear the spec slot to 0 (base behaviour).
    fn clear_out_of_range(&mut self, spec_slot: usize, value: f64, rule_14: bool) -> f64 {
        if value == -1.0 {
            return 0.0;
        }
        let invalid = !value.is_finite()
            || value < 0.0
            || value.fract() != 0.0
            || value > self.live_max_index(rule_14)
            || self.forever_row_missing(value, rule_14);
        if invalid {
            self.character_slots[spec_slot] = 0.0;
            0.0
        } else {
            value
        }
    }

    fn effective_active(&self, spec_slot: usize, selected: f64, rule_14: bool) -> f64 {
        match crate::client_profile::ACTIVE {
            crate::client_profile::ClientProfile::WowForever => {
                self.forever_refreshed(spec_slot, selected, rule_14)
            }
            _ => selected,
        }
    }

    /// Re-read the current spec slot, validate it against the live visible
    /// list, and publish the profile-specific result.
    pub(crate) fn refresh_active_layout(&mut self, spec_slot: usize, rule_14: bool) {
        let stored = self.character_slots[spec_slot];
        let selected = self.clear_out_of_range(spec_slot, stored, rule_14);
        let active = self.effective_active(spec_slot, selected, rule_14);
        self.active_layout = EditModeValue::Number(active);
    }

    /// Validate the current selection on every GetLayouts read. This
    /// clears an out-of-range spec slot and applies Forever Q3 row checks.
    pub(crate) fn validate_active_on_read(&mut self, spec_slot: usize, rule_14: bool) {
        let active = self.initial_active_layout().number().unwrap_or(0.0);
        let selected = self.clear_out_of_range(spec_slot, active, rule_14);
        let published = self.effective_active(spec_slot, selected, rule_14);
        self.active_layout = EditModeValue::Number(published);
    }

    fn reset_retail_file_slots(&mut self) {
        if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Retail {
            return;
        }
        let custom = self.layouts.len() as f64;
        for value in &mut self.character_slots {
            if *value >= 2.0 && *value - 2.0 >= custom {
                *value = 0.0;
            }
        }
    }

    fn visible_rows(&self, rule_14: bool) -> Vec<&LayoutRow> {
        let mut rows: Vec<&LayoutRow> = self
            .layouts
            .iter()
            .filter(|row| row.value.layout_type() != Some(2.0))
            .collect();
        if rule_14 {
            rows.extend(
                self.layouts
                    .iter()
                    .filter(|row| row.value.layout_type() == Some(2.0)),
            );
        }
        rows
    }

    /// Forever ApplyLayoutInfo: selected < 3 publishes the preferred byte
    /// (+0x72 only) except slot 1 forces 2 and selected 2 uses preferred;
    /// selected >= 3 always validates the mapped visible row byte against
    /// the slot (selection 3 maps to the first visible row); otherwise
    /// publishes preferred (or 2 for slot 1).
    fn forever_refreshed(&self, spec: usize, selected: f64, rule_14: bool) -> f64 {
        if selected < 0.0 {
            return 0.0;
        }
        let preferred = f64::from(self.forever_preferred_layout);
        if selected < 3.0 {
            if spec == 1 {
                return 2.0;
            }
            return if selected == 1.0 { selected } else { preferred };
        }
        let presets = self.preset_count();
        let index = (selected - presets - 1.0).max(0.0) as usize;
        let visible = self.visible_rows(rule_14);
        if visible
            .get(index)
            .is_some_and(|row| row.spec_byte == spec as f64)
        {
            return selected;
        }
        if spec == 1 { 2.0 } else { preferred }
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
    additions::register(state, namespace)?;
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
    let rule_14 = game_rule_14_active(state);
    let result = {
        let mut sim = borrow_state_mut(state)?;
        let spec_slot = spec_slot_for(sim.player.active_spec_index);
        let cache = &mut sim.edit_mode_cache;
        cache.validate_active_on_read(spec_slot, rule_14);
        let active = cache.initial_active_layout();
        let layouts = EditModeValue::array(cache.visible_layouts(rule_14));
        EditModeValue::object([("layouts", layouts), ("activeLayout", active)])
    };
    value_to_lua(state, &result)
}

impl EditModeCacheState {
    /// VERIFIED (Q4): kind-1 (Account) bucket first; the kind-2 bucket is
    /// included only when game rule 14 is set. Stored order is the decode
    /// order; the visible order groups type 1 before type 2 (stable).
    fn visible_layouts(&self, rule_14: bool) -> Vec<EditModeValue> {
        self.visible_rows(rule_14)
            .into_iter()
            .map(|row| row.value.clone())
            .collect()
    }
}

pub(super) fn game_rule_14_active(state: &mut LuaState) -> bool {
    // VERIFIED (Q4): the kind-2 bucket needs game rule 14 active.
    // Match C_GameRules.IsGameRuleActive on each profile: Forever tests
    // the stored value; other profiles treat presence as active.
    let key = crate::c_api::c_game_rules::key_from_id(state, 14);
    borrow_state(state).is_ok_and(|sim| match key {
        Some(key) => sim
            .game_rules
            .rules
            .get(&key)
            .is_some_and(|value| rule_value_active_for_profile(value)),
        None => false,
    })
}

fn rule_value_active_for_profile(value: &crate::lua_api::state::GameRuleValue) -> bool {
    crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever
        || crate::c_api::c_game_rules::is_rule_value_active(value)
}

pub(crate) fn game_rule_14_active_sim(sim: &crate::lua_api::state::SimState) -> bool {
    use crate::lua_api::state::GameRuleKey;
    let key = if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        GameRuleKey::Id(14)
    } else {
        GameRuleKey::Name("CharacterlessLogin".to_owned())
    };
    sim.game_rules
        .rules
        .get(&key)
        .is_some_and(rule_value_active_for_profile)
}

impl EditModeValue {
    fn layout_type(&self) -> Option<f64> {
        self.field("layoutType").and_then(EditModeValue::number)
    }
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
    let rule_14 = game_rule_14_active(state);
    let mut sim = borrow_state_mut(state)?;
    let spec_slot = spec_slot_for(sim.player.active_spec_index);
    sim.edit_mode_cache
        .set_active_layout(index, rule_14, spec_slot);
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
) -> bool {
    let account = decode_account_cache(account_cache);
    let layouts = account.layouts.clone();
    let presets = preset_count_for(state);
    let defaults = build_default_account_settings(state);
    let mut sim = match borrow_state_mut(state) {
        Ok(sim) => sim,
        Err(_) => return false,
    };
    let spec_slot = spec_slot_for(sim.player.active_spec_index);
    let rule_14 = game_rule_14_active_sim(&sim);
    let model = &mut sim.edit_mode_cache;
    model.layouts = layouts;
    model.pre_save_rows.clear();
    model.account_settings = Some(merge_account_settings(account.settings, defaults));
    model.character_slots = parse_character_slots(character_cache);
    model.reset_retail_file_slots();
    model.preset_count = presets;
    model.refresh_active_layout(spec_slot, rule_14);
    account.missing_layouts
}

fn merge_account_settings(
    supplied: Vec<EditModeValue>,
    defaults: Vec<EditModeValue>,
) -> Vec<EditModeValue> {
    let mut merged = defaults;
    for setting in supplied {
        replace_or_append_setting(&mut merged, setting);
    }
    sort_account_settings(&mut merged);
    merged
}

/// Exactly five integer slots, no count token (VERIFIED Q3). Stops at the
/// NUL terminator; missing/non-integer slots read 0.
fn parse_character_slots(text: Option<&str>) -> [f64; 5] {
    let mut slots = [0.0; 5];
    let Some(text) = text else { return slots };
    let text = text.split('\0').next().unwrap_or_default();
    for (slot, token) in text.split_whitespace().take(5).enumerate() {
        slots[slot] = token.parse::<i64>().map_or(0.0, |value| value as f64);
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
/// 28=ShowCooldownViewer, 29=ShowPersonalResourceDisplay,
/// 30=ShowEncounterEvents, 31=ShowDamageMeter,
/// 32=ShowExternalDefensives. Name mapping itself
/// is INFERRED; the id set is VERIFIED. Per-profile seeds beyond 70688
/// are UNKNOWN and recorded in the spec.
fn build_default_account_settings_for(ids: &[f64]) -> Vec<EditModeValue> {
    ids.iter()
        .map(|&setting| setting_record(setting, default_setting_value(setting)))
        .collect()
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

fn preset_count_for(state: &mut LuaState) -> f64 {
    if let Some(count) = enum_field_number(state, "EditModePresetLayoutsMeta", "NumValues") {
        return count;
    }
    // VERIFIED (EM2): Forever/PTR Meta.NumValues = 3, Retail = 2, from
    // shipped declarations; the fallback is only for pre-enum envs.
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        3.0
    } else {
        2.0
    }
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
        let values = EditModeValue::from_table_field(&save_info, "layouts")
            .and_then(EditModeValue::table_values)
            .unwrap_or_default();
        let saved: Vec<_> = values
            .into_iter()
            .filter(|row| {
                row.field("layoutType").and_then(EditModeValue::number) != Some(PRESET_LAYOUT_TYPE)
            })
            .collect();
        let previous = std::mem::take(&mut self.layouts);
        let bytes = match_spec_bytes(&previous, &saved);
        if saved.len() < previous.len() {
            self.pre_save_rows = previous;
        } else {
            self.pre_save_rows.clear();
        }
        self.layouts = saved
            .into_iter()
            .zip(bytes)
            .map(|(value, spec_byte)| LayoutRow { value, spec_byte })
            .collect();
        let active = EditModeValue::from_table_field(&save_info, "activeLayout")
            .filter(|value| !matches!(value, EditModeValue::Nil | EditModeValue::Boolean(false)))
            .unwrap_or_else(|| self.initial_active_layout());
        self.active_layout = active;
    }

    /// Preserve a surviving row occurrence across DeleteLayout: the shipped
    /// manager saves after table.remove, then calls OnLayoutDeleted(index).
    /// The index addresses the prior visible order, not storage order.
    pub(super) fn preserve_deleted_row_bytes(
        &mut self,
        deleted_custom_index: usize,
        rule_14: bool,
    ) {
        let previous = std::mem::take(&mut self.pre_save_rows);
        let Some(visible_index) = deleted_custom_index.checked_sub(1) else {
            return;
        };
        let order = visible_storage_order(&previous, rule_14);
        let Some(&storage_index) = order.get(visible_index) else {
            return;
        };
        let survivors: Vec<LayoutRow> = previous
            .into_iter()
            .enumerate()
            .filter(|(position, _)| *position != storage_index)
            .map(|(_, row)| row)
            .collect();
        self.rematch_spec_bytes(&survivors);
    }

    fn rematch_spec_bytes(&mut self, existing: &[LayoutRow]) {
        let bytes = match_spec_bytes_indexed(existing, &self.layouts);
        for (row, byte) in self.layouts.iter_mut().zip(bytes) {
            row.spec_byte = byte;
        }
    }
}

/// Storage positions in published visible order: Account rows first, then
/// Character rows only when game rule 14 exposes them.
fn visible_storage_order(rows: &[LayoutRow], rule_14: bool) -> Vec<usize> {
    let mut order: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| row.value.layout_type() != Some(2.0))
        .map(|(position, _)| position)
        .collect();
    if rule_14 {
        order.extend(
            rows.iter()
                .enumerate()
                .filter(|(_, row)| row.value.layout_type() == Some(2.0))
                .map(|(position, _)| position),
        );
    }
    order
}

/// Saved Lua rows do not publish the header byte. Match each saved row
/// to an unused existing row occurrence in order; otherwise default 0.
fn match_spec_bytes(existing: &[LayoutRow], saved: &[EditModeValue]) -> Vec<f64> {
    let mut used = vec![false; existing.len()];
    saved
        .iter()
        .map(|value| take_spec_byte(existing, value, &mut used))
        .collect()
}

fn take_spec_byte(existing: &[LayoutRow], value: &EditModeValue, used: &mut [bool]) -> f64 {
    for (index, row) in existing.iter().enumerate() {
        if !used[index] && lua_table_value_eq(&row.value, value) {
            used[index] = true;
            return row.spec_byte;
        }
    }
    0.0
}

#[derive(Hash, Eq, PartialEq, Ord, PartialOrd)]
enum MatchKey {
    Nil,
    Bool(bool),
    Number(u64),
    String(String),
    Table(Vec<(MatchField, MatchKey)>),
}

#[derive(Hash, Eq, PartialEq, Ord, PartialOrd)]
enum MatchField {
    Number(u64),
    String(String),
}

fn match_number_key(number: f64) -> Option<u64> {
    if number.is_nan() {
        return None;
    }
    let normalized = if number == 0.0 { 0.0 } else { number };
    Some(normalized.to_bits())
}

fn match_key(value: &EditModeValue) -> Option<MatchKey> {
    match value {
        EditModeValue::Nil => Some(MatchKey::Nil),
        EditModeValue::Boolean(flag) => Some(MatchKey::Bool(*flag)),
        EditModeValue::Number(number) => match_number_key(*number).map(MatchKey::Number),
        EditModeValue::String(text) => Some(MatchKey::String(text.clone())),
        EditModeValue::Table(entries) => table_match_key(entries).map(MatchKey::Table),
    }
}

fn match_field(key: &EditModeKey) -> Option<MatchField> {
    match key {
        EditModeKey::Number(number) => match_number_key(*number).map(MatchField::Number),
        EditModeKey::String(text) => Some(MatchField::String(text.clone())),
    }
}

fn table_match_key(
    entries: &[(EditModeKey, EditModeValue)],
) -> Option<Vec<(MatchField, MatchKey)>> {
    let mut fields = Vec::new();
    for (key, value) in entries {
        if matches!(value, EditModeValue::Nil) {
            continue;
        }
        let field = match_field(key)?;
        fields.push((field, match_key(value)?));
    }
    fields.sort();
    Some(fields)
}

/// Index survivors once for deletion rematching so hidden rows do not
/// restart equality searches; first-unused order is preserved per key.
fn match_spec_bytes_indexed(existing: &[LayoutRow], saved: &[LayoutRow]) -> Vec<f64> {
    let mut queues = survivor_queues(existing);
    saved
        .iter()
        .map(|row| take_indexed_spec_byte(existing, &row.value, &mut queues))
        .collect()
}

fn survivor_queues(existing: &[LayoutRow]) -> HashMap<MatchKey, VecDeque<usize>> {
    let mut queues: HashMap<MatchKey, VecDeque<usize>> = HashMap::new();
    for (index, row) in existing.iter().enumerate() {
        if let Some(key) = match_key(&row.value) {
            queues.entry(key).or_default().push_back(index);
        }
    }
    queues
}

fn take_indexed_spec_byte(
    existing: &[LayoutRow],
    value: &EditModeValue,
    queues: &mut HashMap<MatchKey, VecDeque<usize>>,
) -> f64 {
    let Some(key) = match_key(value) else {
        return 0.0;
    };
    let Some(queue) = queues.get_mut(&key) else {
        return 0.0;
    };
    while let Some(index) = queue.pop_front() {
        let row = &existing[index];
        if lua_table_value_eq(&row.value, value) {
            return row.spec_byte;
        }
    }
    0.0
}

/// Compare decoded and Lua-round-tripped values, treating an explicit Nil
/// field and an absent field as the same (Lua tables omit nil values).
fn lua_table_value_eq(left: &EditModeValue, right: &EditModeValue) -> bool {
    #[cfg(all(test, feature = "client-wowforever"))]
    record_equality_comparison();
    lua_value_eq(left, right)
}

fn lua_value_eq(left: &EditModeValue, right: &EditModeValue) -> bool {
    match (left, right) {
        (EditModeValue::Boolean(a), EditModeValue::Boolean(b)) => a == b,
        (EditModeValue::Number(a), EditModeValue::Number(b)) => a == b,
        (EditModeValue::String(a), EditModeValue::String(b)) => a == b,
        (EditModeValue::Nil, EditModeValue::Nil) => true,
        (EditModeValue::Table(a), EditModeValue::Table(b)) => table_entries_eq(a, b),
        _ => false,
    }
}

fn table_entries_eq(
    left: &[(EditModeKey, EditModeValue)],
    right: &[(EditModeKey, EditModeValue)],
) -> bool {
    let left: Vec<_> = left
        .iter()
        .filter(|(_, value)| !matches!(value, EditModeValue::Nil))
        .collect();
    let right: Vec<_> = right
        .iter()
        .filter(|(_, value)| !matches!(value, EditModeValue::Nil))
        .collect();
    left.len() == right.len()
        && left.iter().all(|(left_key, left_value)| {
            right.iter().any(|(right_key, right_value)| {
                keys_eq(left_key, right_key) && lua_value_eq(left_value, right_value)
            })
        })
}

fn keys_eq(left: &EditModeKey, right: &EditModeKey) -> bool {
    match (left, right) {
        (EditModeKey::Number(a), EditModeKey::Number(b)) => a == b,
        (EditModeKey::String(a), EditModeKey::String(b)) => a == b,
        _ => false,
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
    layouts: Vec<LayoutRow>,
    settings: Vec<EditModeValue>,
    missing_layouts: bool,
}

fn empty_cache() -> ParsedCache {
    ParsedCache {
        layouts: Vec::new(),
        settings: Vec::new(),
        missing_layouts: false,
    }
}

/// Token0 is the version: abort (> 2) BEFORE committing settings, so a
/// `3 ...` prefix applies nothing (VERIFIED Q2). Layouts run until the
/// NUL terminator, never past it (VERIFIED Q2).
fn decode_account_cache(text: Option<&str>) -> ParsedCache {
    let Some(text) = text else {
        return empty_cache();
    };
    let text = text.split('\0').next().unwrap_or_default();
    let mut reader = CacheReader::new(text);
    let Some(version) = reader.read_version() else {
        return empty_cache();
    };
    if version > 2.0 {
        return empty_cache();
    }
    let Some(count) = reader.read_count() else {
        return empty_cache();
    };
    let (settings, complete) = read_cached_account_settings(&mut reader, count);
    if !complete {
        return incomplete_cache(settings);
    }
    let (layouts, truncated) = read_all_layouts(&mut reader, version);
    ParsedCache {
        missing_layouts: truncated,
        layouts,
        settings,
    }
}

fn incomplete_cache(settings: Vec<EditModeValue>) -> ParsedCache {
    ParsedCache {
        layouts: Vec::new(),
        settings,
        missing_layouts: true,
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
            .is_some_and(|b| !b.is_ascii_whitespace())
        {
            self.cursor += 1;
        }
        if start == self.cursor {
            return None;
        }
        std::str::from_utf8(&self.bytes[start..self.cursor]).ok()
    }
    fn peek_token(&mut self) -> Option<&'a str> {
        let saved = self.cursor;
        let token = self.read_token();
        self.cursor = saved;
        token
    }
    fn read_number(&mut self) -> Option<f64> {
        self.read_token()?.parse().ok()
    }
    fn read_int(&mut self) -> Option<i64> {
        self.read_token()?.parse::<i64>().ok()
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
    /// Legacy (version < 2): byte-counted name, length 1..=50 (VERIFIED Q2).
    fn read_counted_name(&mut self, byte_count: usize) -> Option<String> {
        read_counted_name(&self.bytes, &mut self.cursor, byte_count)
    }
}

fn read_counted_name(bytes: &[u8], cursor: &mut usize, byte_count: usize) -> Option<String> {
    let (start, end) = counted_name_span(bytes, cursor, byte_count)?;
    std::str::from_utf8(bytes.get(start..end)?)
        .ok()
        .map(str::to_owned)
}

fn counted_name_span(
    bytes: &[u8],
    cursor: &mut usize,
    byte_count: usize,
) -> Option<(usize, usize)> {
    if byte_count == 0 || byte_count > 50 {
        return None;
    }
    if !bytes.get(*cursor).is_some_and(u8::is_ascii_whitespace) {
        return None;
    }
    let start = *cursor + 1;
    let end = start.checked_add(byte_count)?;
    if !bytes.get(end).is_some_and(u8::is_ascii_whitespace) {
        return None;
    }
    *cursor = end;
    Some((start, end))
}

#[derive(Clone, Copy)]
struct Continuation {
    rows: usize,
    clean: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SystemKind {
    RetailV1,
    RetailV2,
    ForeverV1,
    ForeverV2Low,
    ForeverV2High,
}

impl SystemKind {
    fn from_layout(version: f64, effective_type: i64) -> Self {
        let v2 = version >= 2.0;
        let forever =
            crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever;
        match (forever, v2) {
            (true, true) if effective_type == 5 => Self::ForeverV2High,
            (true, true) => Self::ForeverV2Low,
            (true, false) => Self::ForeverV1,
            (false, true) => Self::RetailV2,
            (false, false) => Self::RetailV1,
        }
    }

    fn v2(self) -> bool {
        !matches!(self, Self::RetailV1 | Self::ForeverV1)
    }

    fn forever(self) -> bool {
        matches!(
            self,
            Self::ForeverV1 | Self::ForeverV2Low | Self::ForeverV2High
        )
    }
}

struct TokenNodes {
    cursors: Vec<usize>,
    by_cursor: Vec<u32>,
}

impl TokenNodes {
    fn new(bytes: &[u8]) -> Self {
        let mut cursors = vec![0];
        let mut by_cursor = vec![u32::MAX; bytes.len() + 1];
        by_cursor[0] = 0;
        let mut cursor = 0;
        while cursor < bytes.len() {
            while bytes.get(cursor).is_some_and(u8::is_ascii_whitespace) {
                cursor += 1;
            }
            if cursor >= bytes.len() {
                break;
            }
            while bytes
                .get(cursor)
                .is_some_and(|byte| !byte.is_ascii_whitespace())
            {
                cursor += 1;
            }
            let node = cursors.len();
            cursors.push(cursor);
            by_cursor[cursor] = node as u32;
        }
        Self { cursors, by_cursor }
    }

    fn len(&self) -> usize {
        self.cursors.len()
    }

    fn cursor(&self, node: usize) -> usize {
        self.cursors[node]
    }

    fn node_at(&self, cursor: usize) -> Option<usize> {
        let node = *self.by_cursor.get(cursor)?;
        (node != u32::MAX).then_some(node as usize)
    }
}

#[derive(Clone, Copy)]
struct RowEdge {
    after_header: usize,
    token1: i64,
    optional: bool,
    next: usize,
}

impl RowEdge {
    fn from_pending(pending: &PendingEdge, next: usize) -> Self {
        Self {
            after_header: pending.after_header,
            token1: pending.token1,
            optional: pending.optional,
            next,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct NodeEdges {
    optional: Option<RowEdge>,
    fallback: Option<RowEdge>,
    optional_header: bool,
}

#[derive(Clone, Copy, Default)]
struct PendingNode {
    optional: Option<PendingEdge>,
    fallback: Option<PendingEdge>,
    optional_header: bool,
}

#[derive(Clone, Copy)]
struct PendingEdge {
    after_header: usize,
    token1: i64,
    optional: bool,
    systems_start: usize,
    count: usize,
    kind: SystemKind,
}

struct SystemForest {
    next: Vec<Option<usize>>,
    continuation: Vec<bool>,
}

impl SystemForest {
    fn build(bytes: &[u8], tokens: &TokenNodes, kind: SystemKind) -> Self {
        let count = tokens.len();
        let mut next = vec![None; count];
        let mut continuation = vec![false; count];
        for node in 0..count {
            let mut reader = CacheReader {
                bytes,
                cursor: tokens.cursor(node),
            };
            if let Some(is_continuation) = scan_system(&mut reader, kind)
                && let Some(next_node) = tokens.node_at(reader.cursor)
            {
                next[node] = Some(next_node);
                continuation[node] = is_continuation;
            }
        }
        Self { next, continuation }
    }
}

struct PendingQuery {
    node: usize,
    optional: bool,
    edge: PendingEdge,
    forest_index: usize,
    start: usize,
    steps: usize,
}

struct EdgeResolver<'a> {
    kinds: &'a [SystemKind],
    forests: &'a [SystemForest],
    edges: Vec<NodeEdges>,
    queries: Vec<PendingQuery>,
}

impl<'a> EdgeResolver<'a> {
    fn new(size: usize, kinds: &'a [SystemKind], forests: &'a [SystemForest]) -> Self {
        Self {
            kinds,
            forests,
            edges: vec![NodeEdges::default(); size],
            queries: Vec::new(),
        }
    }

    fn push(&mut self, node: usize, optional: bool, pending: PendingEdge) {
        if pending.count == 0 {
            let edge = RowEdge::from_pending(&pending, pending.systems_start);
            self.set(node, optional, edge);
            return;
        }
        let Some(forest_index) = self.kinds.iter().position(|&kind| kind == pending.kind) else {
            return;
        };
        if self.forests[forest_index].continuation[pending.systems_start] {
            return;
        }
        self.queries.push(PendingQuery {
            node,
            optional,
            edge: pending,
            forest_index,
            start: pending.systems_start,
            steps: pending.count,
        });
    }

    fn set(&mut self, node: usize, optional: bool, edge: RowEdge) {
        if optional {
            self.edges[node].optional = Some(edge);
        } else {
            self.edges[node].fallback = Some(edge);
        }
    }

    fn finish(mut self) -> Vec<NodeEdges> {
        for forest_index in 0..self.forests.len() {
            let indices: Vec<usize> = (0..self.queries.len())
                .filter(|&index| self.queries[index].forest_index == forest_index)
                .collect();
            let queries: Vec<(usize, usize)> = indices
                .iter()
                .map(|&index| (self.queries[index].start, self.queries[index].steps))
                .collect();
            let answers = resolve_ancestors(&self.forests[forest_index].next, &queries);
            self.apply_answers(&indices, &answers);
        }
        self.edges
    }

    fn apply_answers(&mut self, indices: &[usize], answers: &[Option<usize>]) {
        for (position, answer) in answers.iter().enumerate() {
            let Some(next) = *answer else {
                continue;
            };
            let query = &self.queries[indices[position]];
            let node = query.node;
            let optional = query.optional;
            let edge = RowEdge::from_pending(&query.edge, next);
            self.set(node, optional, edge);
        }
    }
}

struct QueryTable<'a> {
    queries: &'a [(usize, usize)],
    head: Vec<u32>,
    next: Vec<u32>,
}

impl<'a> QueryTable<'a> {
    fn new(node_count: usize, queries: &'a [(usize, usize)]) -> Self {
        let mut head = vec![u32::MAX; node_count];
        let mut next = vec![u32::MAX; queries.len()];
        for (index, (node, _)) in queries.iter().enumerate() {
            next[index] = head[*node];
            head[*node] = index as u32;
        }
        Self {
            queries,
            head,
            next,
        }
    }

    fn answer(&self, node: usize, path: &[usize], results: &mut [Option<usize>]) {
        let depth = path.len() - 1;
        let mut index = self.head[node];
        while index != u32::MAX {
            let query = index as usize;
            let steps = self.queries[query].1;
            if steps <= depth {
                results[query] = Some(path[depth - steps]);
            }
            index = self.next[query];
        }
    }
}

#[derive(Clone, Copy)]
enum WalkStep {
    Enter(usize),
    Exit,
}

struct LayoutGraph {
    tokens: TokenNodes,
    edges: Vec<NodeEdges>,
}

impl LayoutGraph {
    fn build(bytes: &[u8], version: f64) -> Self {
        let tokens = TokenNodes::new(bytes);
        let pending = build_pending_nodes(bytes, version, &tokens);
        let kinds = pending_kinds(&pending);
        let forests: Vec<SystemForest> = kinds
            .iter()
            .map(|&kind| SystemForest::build(bytes, &tokens, kind))
            .collect();
        let edges = resolve_edges(pending, &kinds, &forests);
        Self { tokens, edges }
    }
}

fn build_pending_nodes(bytes: &[u8], version: f64, tokens: &TokenNodes) -> Vec<PendingNode> {
    (0..tokens.len())
        .map(|node| pending_node_edges(bytes, version, node, tokens))
        .collect()
}

fn pending_node_edges(bytes: &[u8], version: f64, node: usize, tokens: &TokenNodes) -> PendingNode {
    let mut reader = CacheReader {
        bytes,
        cursor: tokens.cursor(node),
    };
    let Some(token1) = reader.read_int() else {
        return PendingNode::default();
    };
    let after_header = reader.cursor;
    if version < 2.0 {
        let fallback = pending_legacy_edge(bytes, after_header, token1, tokens);
        return PendingNode {
            fallback,
            ..PendingNode::default()
        };
    }
    pending_v2_node(bytes, version, after_header, token1, tokens)
}

fn pending_v2_node(
    bytes: &[u8],
    version: f64,
    after_header: usize,
    token1: i64,
    tokens: &TokenNodes,
) -> PendingNode {
    let mut probe = CacheReader {
        bytes,
        cursor: after_header,
    };
    let optional_header = optional_header_present(&mut probe, token1);
    let optional = optional_header
        .then(|| pending_v2_edge(bytes, after_header, token1, true, version, tokens))
        .flatten();
    let fallback = pending_v2_edge(bytes, after_header, token1, false, version, tokens);
    PendingNode {
        optional,
        fallback,
        optional_header,
    }
}

fn pending_v2_edge(
    bytes: &[u8],
    after_header: usize,
    token1: i64,
    optional: bool,
    version: f64,
    tokens: &TokenNodes,
) -> Option<PendingEdge> {
    let mut reader = CacheReader {
        bytes,
        cursor: after_header,
    };
    let (_spec_byte, effective) = header_spec_byte(&mut reader, token1, optional)?;
    reader.read_token()?;
    let count = reader.read_count()?;
    let systems_start = tokens.node_at(reader.cursor)?;
    Some(PendingEdge {
        after_header,
        token1,
        optional,
        systems_start,
        count,
        kind: SystemKind::from_layout(version, effective),
    })
}

fn pending_legacy_edge(
    bytes: &[u8],
    after_header: usize,
    token1: i64,
    tokens: &TokenNodes,
) -> Option<PendingEdge> {
    if token1 < 0 {
        return None;
    }
    let mut reader = CacheReader {
        bytes,
        cursor: after_header,
    };
    counted_name_span(bytes, &mut reader.cursor, token1 as usize)?;
    reader.read_int()?;
    let count = reader.read_count()?;
    let systems_start = tokens.node_at(reader.cursor)?;
    Some(PendingEdge {
        after_header,
        token1,
        optional: false,
        systems_start,
        count,
        kind: SystemKind::from_layout(1.0, 0),
    })
}

fn pending_kinds(pending: &[PendingNode]) -> Vec<SystemKind> {
    let mut kinds = Vec::new();
    for node in pending {
        for edge in [node.optional, node.fallback].into_iter().flatten() {
            if !kinds.contains(&edge.kind) {
                kinds.push(edge.kind);
            }
        }
    }
    kinds
}

fn resolve_edges(
    pending: Vec<PendingNode>,
    kinds: &[SystemKind],
    forests: &[SystemForest],
) -> Vec<NodeEdges> {
    let mut resolver = EdgeResolver::new(pending.len(), kinds, forests);
    for (node, pending_node) in pending.into_iter().enumerate() {
        resolver.edges[node].optional_header = pending_node.optional_header;
        if let Some(edge) = pending_node.optional {
            resolver.push(node, true, edge);
        }
        if let Some(edge) = pending_node.fallback {
            resolver.push(node, false, edge);
        }
    }
    resolver.finish()
}

fn child_adjacency(next: &[Option<usize>]) -> (Vec<u32>, Vec<u32>) {
    let mut head = vec![u32::MAX; next.len()];
    let mut sibling = vec![u32::MAX; next.len()];
    for (node, parent) in next.iter().enumerate() {
        if let Some(parent) = parent {
            sibling[node] = head[*parent];
            head[*parent] = node as u32;
        }
    }
    (head, sibling)
}

fn resolve_ancestors(next: &[Option<usize>], queries: &[(usize, usize)]) -> Vec<Option<usize>> {
    let (head, sibling) = child_adjacency(next);
    let table = QueryTable::new(next.len(), queries);
    let mut results = vec![None; queries.len()];
    let mut path = Vec::new();
    let mut todo: Vec<WalkStep> = (0..next.len())
        .rev()
        .filter(|&node| next[node].is_none())
        .map(WalkStep::Enter)
        .collect();
    while let Some(step) = todo.pop() {
        match step {
            WalkStep::Exit => {
                path.pop();
            }
            WalkStep::Enter(node) => {
                path.push(node);
                table.answer(node, &path, &mut results);
                todo.push(WalkStep::Exit);
                let mut child = head[node];
                while child != u32::MAX {
                    todo.push(WalkStep::Enter(child as usize));
                    child = sibling[child as usize];
                }
            }
        }
    }
    results
}

fn read_all_layouts(reader: &mut CacheReader<'_>, version: f64) -> (Vec<LayoutRow>, bool) {
    let graph = LayoutGraph::build(reader.bytes, version);
    let Some(start) = graph.tokens.node_at(reader.cursor) else {
        return (Vec::new(), has_tokens(reader.bytes, reader.cursor));
    };
    let mut recovery = Recovery::new(&graph);
    let plan = recovery.run(start);
    let rows = build_planned_rows(reader.bytes, version, &recovery, start);
    (rows, !plan.clean)
}

fn build_planned_rows(
    bytes: &[u8],
    version: f64,
    recovery: &Recovery<'_>,
    start: usize,
) -> Vec<LayoutRow> {
    let mut rows = Vec::new();
    let mut node = start;
    while let Some(edge) = recovery.choice(node) {
        node = edge.next;
        let row = candidate_reading(
            bytes,
            edge.after_header,
            edge.token1,
            version,
            edge.optional,
        )
        .expect("validated layout edge builds");
        rows.push(row);
    }
    rows
}

struct Recovery<'a> {
    graph: &'a LayoutGraph,
    scores: Vec<Option<Continuation>>,
    choices: Vec<Option<RowEdge>>,
    stack: Vec<RecoveryFrame>,
}

impl<'a> Recovery<'a> {
    fn new(graph: &'a LayoutGraph) -> Self {
        let count = graph.edges.len();
        Self {
            graph,
            scores: vec![None; count],
            choices: vec![None; count],
            stack: Vec::new(),
        }
    }

    fn choice(&self, node: usize) -> Option<RowEdge> {
        self.choices[node]
    }

    fn run(&mut self, start: usize) -> Continuation {
        if let Some(score) = self.scores[start] {
            return score;
        }
        let mut descend = Some(start);
        let mut returned = None;
        loop {
            if let Some(result) = self.step(&mut descend, &mut returned) {
                return result;
            }
        }
    }

    fn step(
        &mut self,
        descend: &mut Option<usize>,
        returned: &mut Option<Continuation>,
    ) -> Option<Continuation> {
        if let Some(node) = descend.take() {
            return self.descend(node, descend, returned);
        }
        let score = returned.take().expect("settled child continuation");
        let frame = self.stack.last_mut().expect("awaiting recovery frame");
        if let Some(next) = frame.absorb_child(score, &self.graph.edges) {
            *descend = Some(next);
            return None;
        }
        let finished = self.stack.pop().expect("completed recovery frame");
        self.finish(finished, returned)
    }

    fn descend(
        &mut self,
        node: usize,
        descend: &mut Option<usize>,
        returned: &mut Option<Continuation>,
    ) -> Option<Continuation> {
        if let Some(score) = self.scores[node] {
            *returned = Some(score);
            return None;
        }
        let (frame, child) = RecoveryFrame::open(node, &self.graph.edges);
        if let Some(next) = child {
            self.stack.push(frame);
            *descend = Some(next);
            return None;
        }
        self.finish(frame, returned)
    }

    fn finish(
        &mut self,
        frame: RecoveryFrame,
        returned: &mut Option<Continuation>,
    ) -> Option<Continuation> {
        self.scores[frame.node] = Some(frame.best_score);
        self.choices[frame.node] = frame.best_choice;
        if self.stack.is_empty() {
            Some(frame.best_score)
        } else {
            *returned = Some(frame.best_score);
            None
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum FrameMode {
    WaitingOptional,
    WaitingOnly,
    WaitingNonOptional,
    Done,
}

struct RecoveryFrame {
    node: usize,
    mode: FrameMode,
    pending: Option<RowEdge>,
    best_score: Continuation,
    best_choice: Option<RowEdge>,
}

impl RecoveryFrame {
    fn open(node: usize, edges: &[NodeEdges]) -> (Self, Option<usize>) {
        let node_edges = edges[node];
        if node_edges.optional_header {
            #[cfg(test)]
            record_parse_attempt();
        }
        if let Some(edge) = node_edges.optional {
            return Self::waiting(node, FrameMode::WaitingOptional, edge);
        }
        #[cfg(test)]
        record_parse_attempt();
        match node_edges.fallback {
            Some(edge) => Self::waiting(node, FrameMode::WaitingOnly, edge),
            None => (Self::leaf(node, edges.len() - 1), None),
        }
    }

    fn waiting(node: usize, mode: FrameMode, edge: RowEdge) -> (Self, Option<usize>) {
        let frame = Self {
            node,
            mode,
            pending: Some(edge),
            best_score: Continuation {
                rows: 0,
                clean: false,
            },
            best_choice: None,
        };
        (frame, Some(edge.next))
    }

    fn leaf(node: usize, end_node: usize) -> Self {
        Self {
            node,
            mode: FrameMode::Done,
            pending: None,
            best_score: Continuation {
                rows: 0,
                clean: node == end_node,
            },
            best_choice: None,
        }
    }

    fn absorb_child(&mut self, child: Continuation, edges: &[NodeEdges]) -> Option<usize> {
        let score = Continuation {
            rows: child.rows + 1,
            clean: child.clean,
        };
        match self.mode {
            FrameMode::WaitingOptional => self.absorb_optional(score, edges),
            FrameMode::WaitingNonOptional => {
                if continuation_better(score, self.best_score) {
                    self.best_score = score;
                    self.best_choice = self.pending.take();
                }
                self.mode = FrameMode::Done;
                None
            }
            FrameMode::WaitingOnly => {
                self.best_score = score;
                self.best_choice = self.pending.take();
                self.mode = FrameMode::Done;
                None
            }
            FrameMode::Done => None,
        }
    }

    fn absorb_optional(&mut self, score: Continuation, edges: &[NodeEdges]) -> Option<usize> {
        self.best_score = score;
        self.best_choice = self.pending.take();
        if score.clean {
            self.mode = FrameMode::Done;
            return None;
        }
        #[cfg(test)]
        record_parse_attempt();
        match edges[self.node].fallback {
            Some(edge) => {
                self.pending = Some(edge);
                self.mode = FrameMode::WaitingNonOptional;
                Some(edge.next)
            }
            None => {
                self.mode = FrameMode::Done;
                None
            }
        }
    }
}

fn continuation_better(candidate: Continuation, best: Continuation) -> bool {
    if candidate.clean != best.clean {
        return candidate.clean;
    }
    candidate.rows > best.rows
}

fn has_tokens(bytes: &[u8], cursor: usize) -> bool {
    bytes
        .get(cursor..)
        .is_some_and(|rest| rest.iter().any(|byte| !byte.is_ascii_whitespace()))
}

fn candidate_reading(
    bytes: &[u8],
    cursor: usize,
    token1: i64,
    version: f64,
    optional: bool,
) -> Option<LayoutRow> {
    let mut scan = CacheReader { bytes, cursor };
    let (value, spec_byte) = if version < 2.0 {
        read_legacy_layout(&mut scan, token1)?
    } else {
        read_v2_layout(&mut scan, token1, version, optional)?
    };
    Some(LayoutRow { value, spec_byte })
}

fn optional_header_present(reader: &mut CacheReader<'_>, token1: i64) -> bool {
    let profile_allows = crate::client_profile::ACTIVE
        != crate::client_profile::ClientProfile::WowForever
        || (4..=5).contains(&token1);
    profile_allows && peek_int(reader).is_some_and(|second| second != -1)
}

/// Header EM2: token1 is kept internal (low byte). Forever: token1 is
/// the type (types > 5 are rejected); only when type >= 4 is an optional
/// second int consumed (!= -1), whose low byte (<= 1 else 0) is the row
/// spec byte. Retail: an optional second int (!= -1) is consumed.
/// Q1: the order of this optional int versus a numeric name is UNKNOWN;
/// each row tries the optional reading first and backtracks without it.
fn header_spec_byte(
    reader: &mut CacheReader<'_>,
    token1: i64,
    allow_optional: bool,
) -> Option<(f64, i64)> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        return forever_header(reader, token1, allow_optional);
    }
    let low = (token1 & 0xff) as f64;
    if allow_optional && let Some(second) = peek_int(reader) {
        if second != -1 {
            reader.read_int()?;
        }
    }
    Some((low, token1))
}

fn forever_header(
    reader: &mut CacheReader<'_>,
    token1: i64,
    allow_optional: bool,
) -> Option<(f64, i64)> {
    if token1 > 5 {
        return None;
    }
    if token1 < 4 {
        return Some((0.0, token1));
    }
    let mut spec_byte = 0.0;
    if allow_optional && let Some(second) = peek_int(reader) {
        if second != -1 {
            reader.read_int()?;
            spec_byte = header_low_byte(second);
        }
    }
    Some((spec_byte, token1))
}

fn header_low_byte(value: i64) -> f64 {
    let low = value & 0xff;
    if low <= 1 { low as f64 } else { 0.0 }
}

fn peek_int(reader: &mut CacheReader<'_>) -> Option<i64> {
    reader
        .peek_token()
        .and_then(|token| token.parse::<i64>().ok())
}

fn read_v2_layout(
    reader: &mut CacheReader<'_>,
    token1: i64,
    version: f64,
    allow_optional: bool,
) -> Option<(EditModeValue, f64)> {
    let (spec_byte, effective) = header_spec_byte(reader, token1, allow_optional)?;
    let name = reader.read_token()?.to_owned();
    let systems = read_systems(reader, effective, version)?;
    Some((build_layout(name, systems), spec_byte))
}

fn read_legacy_layout(reader: &mut CacheReader<'_>, len: i64) -> Option<(EditModeValue, f64)> {
    if len < 0 {
        return None;
    }
    let name = reader.read_counted_name(len as usize)?;
    // INFERRED (base shim metadata form): a numeric field sits between
    // the byte-counted name and the system count; it is not exposed.
    reader.read_int()?;
    let systems = read_systems(reader, 0, 1.0)?;
    Some((build_layout(name, systems), 0.0))
}

fn read_systems(
    reader: &mut CacheReader<'_>,
    effective_type: i64,
    version: f64,
) -> Option<Vec<EditModeValue>> {
    let count = reader.read_count()?;
    let mut systems: Vec<CachedSystem> = Vec::new();
    for _ in 0..count {
        match read_system(reader, effective_type, version)? {
            ParsedSystem::Row(cached) => systems.push(cached),
            ParsedSystem::Continuation(encoded) => {
                systems.last_mut()?.settings.merge_encoded(&encoded);
            }
        }
    }
    Some(systems.into_iter().map(build_system_info).collect())
}

enum ParsedSystem {
    Row(CachedSystem),
    Continuation(String),
}

struct CachedSystem {
    system: f64,
    index: Option<f64>,
    default_position: f64,
    point: String,
    relative_point: Option<String>,
    relative_to: String,
    offset_x: f64,
    offset_y: f64,
    settings: PendingSettings,
}

struct PendingSettings {
    rows: Vec<(f64, f64)>,
    first: HashMap<u64, usize>,
}

impl PendingSettings {
    fn from_encoded(encoded: &str) -> Self {
        let rows = decode_setting_pairs(encoded);
        let mut first = HashMap::new();
        for (index, &(setting, _)) in rows.iter().enumerate() {
            first.entry(setting_key(setting)).or_insert(index);
        }
        #[cfg(test)]
        record_setting_work(rows.len());
        Self { rows, first }
    }

    fn merge_encoded(&mut self, encoded: &str) {
        for (setting, value) in decode_setting_pairs(encoded) {
            self.merge_pair(setting, value);
        }
    }

    fn merge_pair(&mut self, setting: f64, value: f64) {
        #[cfg(test)]
        record_setting_work(1);
        let key = setting_key(setting);
        if let Some(&index) = self.first.get(&key) {
            self.rows[index] = (setting, value);
        } else {
            self.first.insert(key, self.rows.len());
            self.rows.push((setting, value));
        }
    }

    fn into_records(self) -> Vec<EditModeValue> {
        setting_records(self.rows)
    }
}

fn setting_key(setting: f64) -> u64 {
    if setting == 0.0 { 0 } else { setting.to_bits() }
}

/// VERIFIED EM1/EM3. Retail: t1 system, t2 systemIndex, t3 bool, t4 point,
/// t5 relativePoint, t6 relativeTo, t7/t8 offsets, secondary (v2 only),
/// one settings string. Forever: t1 system, t2 systemIndex, t3 bool,
/// t4 point, t5 string relativeTo, t6/t7 offsets; type>=5 consumes a
/// secondary block whose anchorInfo2 mapping is UNKNOWN (Q2); final
/// token is settings.
/// `systemIndex` -1 publishes nil on both builds (EM3). A `-1`
/// continuation merges its settings into the previous entry (Q2).
fn read_system(
    reader: &mut CacheReader<'_>,
    effective_type: i64,
    version: f64,
) -> Option<ParsedSystem> {
    #[cfg(test)]
    record_system_read();
    let kind = SystemKind::from_layout(version, effective_type);
    let system = reader.read_int()? as f64;
    let raw_index = reader.read_int()? as f64;
    let default_position = reader.read_int()? as f64;
    if system == -1.0 {
        return read_continuation(reader, version).map(ParsedSystem::Continuation);
    }
    let anchor = scan_anchor(reader, kind)?;
    scan_secondary(reader, kind)?;
    let settings = PendingSettings::from_encoded(reader.read_token()?);
    let cached = cached_system(system, raw_index, default_position, anchor, settings);
    Some(ParsedSystem::Row(cached))
}

fn cached_system(
    system: f64,
    raw_index: f64,
    default_position: f64,
    anchor: RawAnchor<'_>,
    settings: PendingSettings,
) -> CachedSystem {
    CachedSystem {
        system,
        index: adjust_system_index(raw_index),
        default_position,
        point: frame_point(anchor.point),
        relative_point: anchor.relative_point.map(frame_point),
        relative_to: anchor.relative_to.to_owned(),
        offset_x: anchor.offset_x,
        offset_y: anchor.offset_y,
        settings,
    }
}

struct RawAnchor<'a> {
    point: f64,
    relative_point: Option<f64>,
    relative_to: &'a str,
    offset_x: f64,
    offset_y: f64,
}

fn scan_anchor<'a>(reader: &mut CacheReader<'a>, kind: SystemKind) -> Option<RawAnchor<'a>> {
    if kind.v2() && kind.forever() {
        return scan_forever_anchor(reader);
    }
    scan_retail_anchor(reader)
}

fn scan_retail_anchor<'a>(reader: &mut CacheReader<'a>) -> Option<RawAnchor<'a>> {
    let point = reader.read_int()? as f64;
    let relative_point = reader.read_int()? as f64;
    let relative_to = reader.read_token()?;
    if relative_to.parse::<f64>().is_ok() {
        return None;
    }
    let offset_x = reader.read_number()?;
    let offset_y = reader.read_number()?;
    Some(RawAnchor {
        point,
        relative_point: Some(relative_point),
        relative_to,
        offset_x,
        offset_y,
    })
}

/// Forever (VERIFIED EM3): t4 int -> point, t5 string -> relativeTo,
/// t6/t7 floats -> offsets. The relativePoint default is UNKNOWN (Q2);
/// do not fabricate a value.
fn scan_forever_anchor<'a>(reader: &mut CacheReader<'a>) -> Option<RawAnchor<'a>> {
    let point = reader.read_int()? as f64;
    let relative_to = reader.read_token()?;
    if relative_to.parse::<f64>().is_ok() {
        return None;
    }
    let offset_x = reader.read_number()?;
    let offset_y = reader.read_number()?;
    Some(RawAnchor {
        point,
        relative_point: None,
        relative_to,
        offset_x,
        offset_y,
    })
}

/// Secondary token handling (Q2): the destination mapping into
/// anchorInfo2 is UNKNOWN, so consume the verified token count without
/// publishing an invented field or overwriting the primary anchor.
/// Retail v2 reads it always; Forever only when type >= 5.
fn scan_secondary(reader: &mut CacheReader<'_>, kind: SystemKind) -> Option<()> {
    if matches!(kind, SystemKind::RetailV2 | SystemKind::ForeverV2High) {
        return scan_secondary_block(reader);
    }
    Some(())
}

fn scan_secondary_block(reader: &mut CacheReader<'_>) -> Option<()> {
    let secondary = reader.read_int()?;
    if secondary == -1 {
        return Some(());
    }
    reader.read_int()?;
    reader.read_token()?;
    reader.read_number()?;
    reader.read_number()?;
    Some(())
}

fn scan_system(reader: &mut CacheReader<'_>, kind: SystemKind) -> Option<bool> {
    let system = reader.read_int()?;
    reader.read_int()?;
    reader.read_int()?;
    if system == -1 {
        scan_continuation(reader, kind.v2())?;
        return Some(true);
    }
    scan_anchor(reader, kind)?;
    scan_secondary(reader, kind)?;
    reader.read_token()?;
    Some(false)
}

/// `-1` continuation (INFERRED Q2): skip anchor reads and fold its
/// settings into the previous entry. The remaining tokens are the
/// optional secondary int (v2) and the settings string. Which prefix
/// tokens the native `-1` row carries beyond system/index/default is
/// INFERRED.
fn scan_continuation<'a>(reader: &mut CacheReader<'a>, v2: bool) -> Option<&'a str> {
    if v2 && peek_int(reader).is_some() {
        reader.read_int()?;
    }
    reader.read_token()
}

fn read_continuation(reader: &mut CacheReader<'_>, version: f64) -> Option<String> {
    scan_continuation(reader, version >= 2.0).map(str::to_owned)
}

/// VERIFIED EM3: `-1` publishes nil; other indices publish stored + 1.
fn adjust_system_index(raw: f64) -> Option<f64> {
    (raw != -1.0).then_some(raw + 1.0)
}

fn is_status_tracking_hidden(system: f64, default_position: f64) -> bool {
    // INFERRED (former shim): StatusTrackingBar hidden when not in default
    // position. 15 is its index in shipped Enum.EditModeSystem order.
    system == 15.0 && default_position == 0.0
}

fn build_system_info(cached: CachedSystem) -> EditModeValue {
    let hidden = is_status_tracking_hidden(cached.system, cached.default_position);
    let anchor = build_anchor_info(&cached);
    let settings = cached.settings.into_records();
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
        ("anchorInfo", anchor),
        ("settings", EditModeValue::array(settings)),
    ])
}

fn build_anchor_info(cached: &CachedSystem) -> EditModeValue {
    let mut fields = vec![(
        "point".to_owned(),
        EditModeValue::String(cached.point.clone()),
    )];
    if let Some(relative_point) = &cached.relative_point {
        fields.push((
            "relativePoint".to_owned(),
            EditModeValue::String(relative_point.clone()),
        ));
    }
    fields.push((
        "relativeTo".to_owned(),
        EditModeValue::String(cached.relative_to.clone()),
    ));
    fields.push(("offsetX".to_owned(), EditModeValue::Number(cached.offset_x)));
    fields.push(("offsetY".to_owned(), EditModeValue::Number(cached.offset_y)));
    EditModeValue::Table(
        fields
            .into_iter()
            .map(|(key, value)| (EditModeKey::String(key), value))
            .collect(),
    )
}

fn build_layout(name: String, systems: Vec<EditModeValue>) -> EditModeValue {
    EditModeValue::object([
        ("layoutName", EditModeValue::String(name)),
        ("layoutType", EditModeValue::Number(ACCOUNT_LAYOUT_TYPE)),
        ("systems", EditModeValue::array(systems)),
    ])
}

/// VERIFIED (Q2): digit = byte - 35, valid value bytes 35..=127;
/// radix-93 most-significant-first on a repeated setting; setting byte
/// 34 is the -1 escape that folds into the previous value
/// (+= 90 * chunk). Out-of-range bytes drop the pair (native rejection
/// is UNKNOWN).
fn decode_setting_pairs(encoded: &str) -> Vec<(f64, f64)> {
    let mut settings: Vec<(f64, f64)> = Vec::new();
    for pair in encoded.as_bytes().chunks_exact(2) {
        let Some((setting, chunk)) = setting_pair(pair) else {
            continue;
        };
        apply_setting_chunk(&mut settings, setting, chunk);
    }
    #[cfg(test)]
    record_setting_work(settings.len());
    settings
}

fn setting_records(settings: Vec<(f64, f64)>) -> Vec<EditModeValue> {
    #[cfg(test)]
    record_setting_work(settings.len());
    settings
        .into_iter()
        .map(|(setting, value)| setting_record(setting, value))
        .collect()
}

fn setting_pair(pair: &[u8]) -> Option<(f64, f64)> {
    let setting = match pair[0] {
        34 => -1.0,
        byte @ 35..=127 => f64::from(byte) - 35.0,
        _ => return None,
    };
    let chunk = (35..=127)
        .contains(&pair[1])
        .then(|| f64::from(pair[1]) - 35.0)?;
    Some((setting, chunk))
}

fn apply_setting_chunk(settings: &mut Vec<(f64, f64)>, setting: f64, chunk: f64) {
    if setting == -1.0 {
        if let Some((_, value)) = settings.last_mut() {
            *value += 90.0 * chunk;
        }
        return;
    }
    match settings.last_mut() {
        Some((last, value)) if *last == setting => *value = *value * 93.0 + chunk,
        _ => settings.push((setting, chunk)),
    }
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

#[cfg(test)]
thread_local! {
    static PARSE_ATTEMPTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static SYSTEM_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static SETTING_WORK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(all(test, feature = "client-wowforever"))]
thread_local! {
    static EQUALITY_COMPARISONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn record_parse_attempt() {
    PARSE_ATTEMPTS.with(|count| count.set(count.get() + 1));
}

#[cfg(test)]
fn record_system_read() {
    SYSTEM_READS.with(|count| count.set(count.get() + 1));
}

#[cfg(test)]
fn reset_parse_attempts() {
    PARSE_ATTEMPTS.with(|count| count.set(0));
}

#[cfg(test)]
fn parse_attempt_count() -> usize {
    PARSE_ATTEMPTS.with(std::cell::Cell::get)
}

#[cfg(test)]
fn system_read_count() -> usize {
    SYSTEM_READS.with(std::cell::Cell::get)
}

#[cfg(test)]
fn reset_system_reads() {
    SYSTEM_READS.with(|count| count.set(0));
}

#[cfg(test)]
fn record_setting_work(amount: usize) {
    SETTING_WORK.with(|count| count.set(count.get() + amount));
}

#[cfg(test)]
fn reset_setting_work() {
    SETTING_WORK.with(|count| count.set(0));
}

#[cfg(test)]
fn setting_work_count() -> usize {
    SETTING_WORK.with(std::cell::Cell::get)
}

#[cfg(all(test, feature = "client-wowforever"))]
fn record_equality_comparison() {
    EQUALITY_COMPARISONS.with(|count| count.set(count.get() + 1));
}

#[cfg(all(test, feature = "client-wowforever"))]
fn reset_equality_comparisons() {
    EQUALITY_COMPARISONS.with(|count| count.set(0));
}

#[cfg(all(test, feature = "client-wowforever"))]
fn equality_comparison_count() -> usize {
    EQUALITY_COMPARISONS.with(std::cell::Cell::get)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncated_stream_recovery_attempts_stay_linear() {
        let rows = (1..=20)
            .map(|index| format!("2 A{index} 0"))
            .collect::<Vec<_>>()
            .join(" ");
        let text = format!("2 0 {rows} 3 New 1\0");
        reset_parse_attempts();
        let parsed = decode_account_cache(Some(&text));
        assert!(parsed.missing_layouts);
        assert_eq!(parsed.layouts.len(), 20);
        assert_eq!(parse_attempt_count(), 21);
    }

    #[test]
    fn complete_stream_preferred_without_false_truncation() {
        let complete =
            if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
                "2 0 4 1 0 1 8 0 1 6 UIParent 35 145 ##\0"
            } else {
                "2 0 4 1 0 1 8 0 1 6 6 UIParent 35 145 -1 ##\0"
            };
        let parsed = decode_account_cache(Some(complete));
        assert!(!parsed.missing_layouts, "complete stream is not truncated");
        assert_eq!(parsed.layouts.len(), 1);
        assert_eq!(
            parsed.layouts[0].value.layout_type(),
            Some(ACCOUNT_LAYOUT_TYPE)
        );
        let truncated = decode_account_cache(Some("2 0 4 1 A 0 3 New 1\0"));
        assert!(truncated.missing_layouts, "damaged stream still warns");
    }

    fn layout_name(row: &LayoutRow) -> &str {
        match row.value.field("layoutName") {
            Some(EditModeValue::String(name)) => name.as_str(),
            _ => "",
        }
    }

    fn layout_systems(row: &LayoutRow) -> Vec<EditModeValue> {
        row.value
            .field("systems")
            .cloned()
            .and_then(EditModeValue::table_values)
            .unwrap_or_default()
    }

    fn number_field(value: &EditModeValue, name: &str) -> Option<f64> {
        value.field(name).and_then(EditModeValue::number)
    }

    fn bool_field(value: &EditModeValue, name: &str) -> Option<bool> {
        match value.field(name) {
            Some(EditModeValue::Boolean(flag)) => Some(*flag),
            _ => None,
        }
    }

    fn string_field<'a>(value: &'a EditModeValue, name: &str) -> Option<&'a str> {
        match value.field(name) {
            Some(EditModeValue::String(text)) => Some(text.as_str()),
            _ => None,
        }
    }

    fn setting_rows(system: &EditModeValue) -> Vec<EditModeValue> {
        system
            .field("settings")
            .cloned()
            .and_then(EditModeValue::table_values)
            .unwrap_or_default()
    }

    fn setting_fields(row: &EditModeValue) -> (Option<f64>, Option<f64>) {
        (number_field(row, "setting"), number_field(row, "value"))
    }

    fn required_system_stream() -> String {
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
            "2 0 2 A 1 0 1 0 4 UIParent 12.5 -34 ##\0".to_owned()
        } else {
            "2 0 2 A 1 0 1 0 4 4 UIParent 12.5 -34 -1 ##\0".to_owned()
        }
    }

    fn assert_positive_system_control() {
        reset_system_reads();
        let parsed = decode_account_cache(Some(&required_system_stream()));
        assert!(!parsed.missing_layouts);
        assert_eq!(parsed.layouts.len(), 1);
        assert_eq!(layout_name(&parsed.layouts[0]), "A");
        let systems = layout_systems(&parsed.layouts[0]);
        assert_eq!(systems.len(), 1);
        let system = &systems[0];
        assert_eq!(number_field(system, "system"), Some(0.0));
        assert_eq!(number_field(system, "systemIndex"), Some(2.0));
        assert_eq!(bool_field(system, "isInDefaultPosition"), Some(false));
        assert_eq!(bool_field(system, "hidden"), Some(false));
        let anchor = system.field("anchorInfo").expect("anchor");
        assert_eq!(number_field(anchor, "offsetX"), Some(12.5));
        assert_eq!(number_field(anchor, "offsetY"), Some(-34.0));
        assert_eq!(string_field(anchor, "point"), Some("CENTER"));
        assert_eq!(string_field(anchor, "relativeTo"), Some("UIParent"));
        let settings = setting_rows(system);
        assert_eq!(settings.len(), 1);
        assert_eq!(setting_fields(&settings[0]), (Some(0.0), Some(0.0)));
        assert_eq!(
            system_read_count(),
            1,
            "positive control measures one system read"
        );
    }

    fn continuation_prefix(n: usize) -> String {
        let row =
            if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
                "0 1 0 0 UIParent 0.5 0"
            } else {
                "0 1 0 0 0 UIParent 0.5 0 -1"
            };
        format!("2 0 4 7 {} {row} ", n + 1)
    }

    fn reviewer_continuation_stream(n: usize) -> String {
        let mut text = continuation_prefix(n);
        text.push_str(&"##$#".repeat(n));
        text.push_str(&" -1 0 0 -1 #$".repeat(n));
        text.push('\0');
        text
    }

    fn adversarial_continuation_stream(n: usize) -> String {
        let mut text = continuation_prefix(n);
        text.push_str(&"##$#".repeat(n));
        text.push_str("%#");
        text.push_str(&" -1 0 0 -1 %$".repeat(n));
        text.push('\0');
        text
    }

    fn parse_with_setting_work(stream: &str) -> (usize, ParsedCache) {
        reset_setting_work();
        let parsed = decode_account_cache(Some(stream));
        (setting_work_count(), parsed)
    }

    fn reviewer_merged_settings(parsed: &ParsedCache, n: usize) {
        assert!(!parsed.missing_layouts);
        assert_eq!(parsed.layouts.len(), 1);
        assert_eq!(layout_name(&parsed.layouts[0]), "7");
        let systems = layout_systems(&parsed.layouts[0]);
        assert_eq!(systems.len(), 1);
        let settings = setting_rows(&systems[0]);
        assert_eq!(settings.len(), 2 * n);
        assert_eq!(setting_fields(&settings[0]), (Some(0.0), Some(1.0)));
        assert_eq!(setting_fields(&settings[1]), (Some(1.0), Some(0.0)));
        assert_eq!(setting_fields(&settings[2]), (Some(0.0), Some(0.0)));
        assert_eq!(setting_fields(&settings[2 * n - 1]), (Some(1.0), Some(0.0)));
    }

    fn adversarial_merged_settings(parsed: &ParsedCache, n: usize) {
        assert!(!parsed.missing_layouts);
        assert_eq!(parsed.layouts.len(), 1);
        assert_eq!(layout_name(&parsed.layouts[0]), "7");
        let systems = layout_systems(&parsed.layouts[0]);
        assert_eq!(systems.len(), 1);
        let settings = setting_rows(&systems[0]);
        assert_eq!(settings.len(), 2 * n + 1);
        assert_eq!(setting_fields(&settings[0]), (Some(0.0), Some(0.0)));
        assert_eq!(setting_fields(&settings[1]), (Some(1.0), Some(0.0)));
        assert_eq!(setting_fields(&settings[2 * n - 1]), (Some(1.0), Some(0.0)));
        assert_eq!(setting_fields(&settings[2 * n]), (Some(2.0), Some(1.0)));
    }

    #[test]
    fn reviewer_continuation_settings_work_scales_linearly() {
        let (work, parsed) = parse_with_setting_work(&reviewer_continuation_stream(100));
        let (double_work, doubled) = parse_with_setting_work(&reviewer_continuation_stream(200));
        reviewer_merged_settings(&parsed, 100);
        reviewer_merged_settings(&doubled, 200);
        assert!(work > 0, "reviewer setting work is positive");
        assert!(double_work > work, "reviewer setting work increases");
        assert!(
            double_work <= work * 2 + 4,
            "reviewer setting work {work} -> {double_work}"
        );
    }

    #[test]
    fn adversarial_continuation_settings_work_scales_linearly() {
        let (work, parsed) = parse_with_setting_work(&adversarial_continuation_stream(100));
        let (double_work, doubled) = parse_with_setting_work(&adversarial_continuation_stream(200));
        adversarial_merged_settings(&parsed, 100);
        adversarial_merged_settings(&doubled, 200);
        assert!(work > 0, "adversarial setting work is positive");
        assert!(double_work > work, "adversarial setting work increases");
        assert!(
            double_work <= work * 2 + 4,
            "adversarial setting work {work} -> {double_work}"
        );
    }

    fn test_row(name: &str, layout_type: f64, spec_byte: f64) -> LayoutRow {
        LayoutRow {
            value: EditModeValue::object([
                ("layoutName", EditModeValue::String(name.to_owned())),
                ("layoutType", EditModeValue::Number(layout_type)),
            ]),
            spec_byte,
        }
    }

    fn permute_rows(rows: &mut Vec<LayoutRow>, start: usize, out: &mut Vec<Vec<LayoutRow>>) {
        if start == rows.len() {
            out.push(rows.clone());
            return;
        }
        for index in start..rows.len() {
            rows.swap(start, index);
            permute_rows(rows, start + 1, out);
            rows.swap(start, index);
        }
    }

    fn assert_deletion_permutations(previous: &[LayoutRow], rule_14: bool) {
        let order = visible_storage_order(previous, rule_14);
        for visible_index in 1..=order.len() {
            let saved: Vec<_> = order
                .iter()
                .enumerate()
                .filter(|(position, _)| *position + 1 != visible_index)
                .map(|(_, &storage)| previous[storage].value.clone())
                .collect();
            let expected: Vec<f64> = order
                .iter()
                .enumerate()
                .filter(|(position, _)| *position + 1 != visible_index)
                .map(|(_, &storage)| previous[storage].spec_byte)
                .collect();
            let mut cache = EditModeCacheState::default();
            cache.pre_save_rows = previous.to_vec();
            cache.layouts = saved
                .into_iter()
                .map(|value| LayoutRow {
                    value,
                    spec_byte: 99.0,
                })
                .collect();
            cache.preserve_deleted_row_bytes(visible_index, rule_14);
            let actual: Vec<f64> = cache.layouts.iter().map(|row| row.spec_byte).collect();
            assert_eq!(actual, expected, "permutation deletion mapping");
        }
    }

    #[cfg(feature = "client-wowforever")]
    fn save_hidden_character_scaling_rows(env: &crate::lua_api::WowLuaEnv, n: usize) {
        env.exec(&format!(
            "local layouts = {{}}
for _ = 1, {n} do
    table.insert(layouts, {{layoutType = 2, layoutName = 'C', systems = {{}}}})
end
for _ = 1, {accounts} do
    table.insert(layouts, {{layoutType = 1, layoutName = 'A', systems = {{}}}})
end
C_EditMode.SaveLayouts({{activeLayout = 1, layouts = layouts}})",
            n = n,
            accounts = n + 1,
        ))
        .expect("save n Characters and n+1 Accounts");
    }

    #[cfg(feature = "client-wowforever")]
    fn remove_first_visible_account(env: &crate::lua_api::WowLuaEnv, n: usize) {
        let remaining: i32 = env
            .eval(
                "local t = C_EditMode.GetLayouts()
table.remove(t.layouts, 1)
t.activeLayout = 1
C_EditMode.SaveLayouts(t)
return #t.layouts",
            )
            .expect("remove first visible Account and save");
        assert_eq!(
            remaining as usize, n,
            "GetLayouts exposes only Account rows"
        );
    }

    #[cfg(feature = "client-wowforever")]
    fn hidden_character_deletion_comparisons(n: usize) -> usize {
        let env = crate::lua_api::WowLuaEnv::new().expect("Lua environment");
        save_hidden_character_scaling_rows(&env, n);
        remove_first_visible_account(&env, n);
        reset_equality_comparisons();
        env.exec("C_EditMode.OnLayoutDeleted(4)")
            .expect("notify deleted custom index 1");
        let (active, count): (i32, i32) = env
            .eval(
                "local info = C_EditMode.GetLayouts()
return info.activeLayout, #info.layouts",
            )
            .expect("read layouts after deletion");
        assert_eq!(
            (active, count as usize),
            (1, n),
            "deletion keeps survivor rows"
        );
        equality_comparison_count()
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn hidden_character_deletion_rematch_comparisons_scale_linearly() {
        let comparisons = hidden_character_deletion_comparisons(100);
        let double_comparisons = hidden_character_deletion_comparisons(200);
        assert!(comparisons > 0, "deletion comparison work is positive");
        assert!(
            double_comparisons > comparisons,
            "deletion comparison work increases"
        );
        assert!(
            double_comparisons <= comparisons * 2 + 4,
            "hidden Character deletion comparisons {comparisons} -> {double_comparisons}"
        );
    }

    #[test]
    fn deletion_storage_mapping_preserves_visible_survivor_bytes_for_all_permutations() {
        let mut seed = vec![
            test_row("A", 1.0, 0.0),
            test_row("A", 1.0, 1.0),
            test_row("B", 1.0, 0.0),
            test_row("C", 2.0, 0.0),
            test_row("C", 2.0, 1.0),
        ];
        let mut permutations = Vec::new();
        permute_rows(&mut seed, 0, &mut permutations);
        for previous in permutations {
            for rule_14 in [false, true] {
                assert_deletion_permutations(&previous, rule_14);
            }
        }
    }

    fn parsed_layout_names(parsed: &ParsedCache) -> Vec<String> {
        parsed
            .layouts
            .iter()
            .map(|row| layout_name(row).to_owned())
            .collect()
    }

    #[cfg(not(feature = "client-wowforever"))]
    fn ambiguous_block_stream(
        blocks: usize,
        count_for: impl Fn(usize) -> usize,
        tail: &str,
    ) -> String {
        let mut text = String::from("2 0 2 A 0 2 B 0");
        for index in 0..blocks {
            let count = count_for(blocks - index);
            text.push_str(&format!(" 4 7 0 {count} 8 2 0 4 1 X 0 0 3 0"));
        }
        text.push_str(tail);
        text
    }

    fn ambiguous_recovery_stream(blocks: usize) -> String {
        let mut text = String::from("2 0");
        for k in (0..blocks).rev() {
            text.push_str(&format!(" 4 1 {k} 0 8 1 0 4 X 0 0 3 0 0"));
        }
        text
    }

    fn assert_retail_ambiguous_zero_system_reads(blocks: usize, text: &str, parsed: &ParsedCache) {
        assert_eq!(
            system_read_count(),
            0,
            "zero-system winner constructs no systems"
        );
        assert!(!parsed.missing_layouts);
        assert_eq!(parsed.layouts.len(), 4 * blocks);
        assert_eq!(layout_name(&parsed.layouts[0]), "99");
        assert_eq!(layout_name(&parsed.layouts[2]), "X");
        reset_system_reads();
        let truncated = decode_account_cache(Some(&format!("{text} 3 New 1\0")));
        assert!(truncated.missing_layouts);
        assert_eq!(truncated.layouts.len(), 4 * blocks);
        assert_eq!(
            system_read_count(),
            0,
            "zero-system truncated winner constructs no systems"
        );
    }

    fn assert_forever_zero_system_stream() {
        reset_system_reads();
        let zero = decode_account_cache(Some("2 0 4 1 A 0\0"));
        assert_eq!(
            system_read_count(),
            0,
            "zero-system Forever winner constructs no systems"
        );
        assert!(!zero.missing_layouts);
        assert_eq!(parsed_layout_names(&zero), ["A"]);
        assert!(
            zero.layouts
                .iter()
                .all(|row| layout_systems(row).is_empty())
        );
    }

    #[test]
    fn ambiguous_recovery_system_reads_stay_linear() {
        let blocks = 100;
        let text = ambiguous_recovery_stream(blocks);
        reset_system_reads();
        let parsed = decode_account_cache(Some(&format!("{text}\0")));
        let reads = system_read_count();
        assert!(reads <= 2 * blocks, "bounded system scans");
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
            assert_forever_zero_system_stream();
        } else {
            assert_retail_ambiguous_zero_system_reads(blocks, &text, &parsed);
        }
        assert_positive_system_control();
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn complete_short_stream_preferred_over_incomplete_optional_rows() {
        let input = "2 0 4 7 0 0 1 0 0 B 1 8 0 1 6 UIParent 35 145 ##\0";
        let parsed = decode_account_cache(Some(input));
        assert!(
            !parsed.missing_layouts,
            "complete short stream is not truncated"
        );
        let expected: Vec<_> = ["7", "1", "B"].into_iter().map(str::to_owned).collect();
        assert_eq!(parsed_layout_names(&parsed), expected);
        let systems = layout_systems(&parsed.layouts[2]);
        assert_eq!(systems.len(), 1);
        assert_eq!(
            systems[0].field("system").and_then(EditModeValue::number),
            Some(8.0)
        );
        let varied = "2 0 4 9 0 0 2 0 0 C 1 5 2 0 8 WorldFrame 12.5 -3 #$\0";
        let parsed_varied = decode_account_cache(Some(varied));
        assert!(!parsed_varied.missing_layouts);
        let varied_names: Vec<_> = ["9", "2", "C"].into_iter().map(str::to_owned).collect();
        assert_eq!(parsed_layout_names(&parsed_varied), varied_names);
        let varied_systems = layout_systems(&parsed_varied.layouts[2]);
        assert_eq!(number_field(&varied_systems[0], "system"), Some(5.0));
        assert_eq!(number_field(&varied_systems[0], "systemIndex"), Some(3.0));
        let damaged = "2 0 4 7 0 0 1 0 0 B 1 8 0 1 6 UIParent 35 145\0";
        assert!(decode_account_cache(Some(damaged)).missing_layouts);
    }

    #[cfg(not(feature = "client-wowforever"))]
    #[test]
    fn reviewer_ambiguous_blocks_system_reads_stay_linear() {
        let blocks = 99;
        let text = ambiguous_block_stream(blocks, |k| k, " 4 7 0 0 X 0\0");
        reset_system_reads();
        let parsed = decode_account_cache(Some(&text));
        assert_eq!(
            system_read_count(),
            0,
            "zero-system winner constructs no systems"
        );
        assert!(!parsed.missing_layouts);
        assert_eq!(parsed.layouts.len(), 2 + 4 * blocks + 2);
        let names: Vec<_> = parsed_layout_names(&parsed);
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        assert_eq!(&names[..6], ["A", "B", "7", "2", "X", "3"]);
        assert_eq!(&names[names.len() - 2..], ["7", "X"]);
        assert!(
            parsed
                .layouts
                .iter()
                .all(|row| layout_systems(row).is_empty())
        );
        assert_positive_system_control();
    }

    #[cfg(not(feature = "client-wowforever"))]
    #[test]
    fn adversarial_ambiguous_blocks_system_reads_stay_linear() {
        let blocks = 137;
        let text = ambiguous_block_stream(blocks, |_| blocks + 50, " 4 7 0 0 X 0\0");
        reset_system_reads();
        let parsed = decode_account_cache(Some(&text));
        assert_eq!(
            system_read_count(),
            0,
            "zero-system winner constructs no systems"
        );
        assert!(!parsed.missing_layouts);
        assert_eq!(parsed.layouts.len(), 2 + 4 * blocks + 2);
        let names: Vec<_> = parsed_layout_names(&parsed);
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        assert_eq!(&names[..6], ["A", "B", "7", "2", "X", "3"]);
        assert_eq!(&names[names.len() - 2..], ["7", "X"]);
        assert!(
            parsed
                .layouts
                .iter()
                .all(|row| layout_systems(row).is_empty())
        );
        assert_positive_system_control();
    }
}
