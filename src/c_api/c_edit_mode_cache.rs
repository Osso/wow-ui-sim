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
use std::collections::HashMap;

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

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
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
    pub(super) fn preserve_deleted_row_bytes(&mut self, deleted_custom_index: usize) {
        let previous = std::mem::take(&mut self.pre_save_rows);
        if previous.len() != self.layouts.len() + 1 {
            return;
        }
        let Some(index) = deleted_custom_index.checked_sub(1) else {
            return;
        };
        if index >= previous.len() {
            return;
        }
        let survivors: Vec<LayoutRow> = previous
            .into_iter()
            .enumerate()
            .filter(|(position, _)| *position != index)
            .map(|(_, row)| row)
            .collect();
        let values: Vec<EditModeValue> = self.layouts.iter().map(|row| row.value.clone()).collect();
        let bytes = match_spec_bytes(&survivors, &values);
        for (row, byte) in self.layouts.iter_mut().zip(bytes) {
            row.spec_byte = byte;
        }
    }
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

/// Compare decoded and Lua-round-tripped values, treating an explicit Nil
/// field and an absent field as the same (Lua tables omit nil values).
fn lua_table_value_eq(left: &EditModeValue, right: &EditModeValue) -> bool {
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
                keys_eq(left_key, right_key) && lua_table_value_eq(left_value, right_value)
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
    let name = std::str::from_utf8(bytes.get(start..end)?).ok()?.to_owned();
    *cursor = end;
    Some(name)
}

#[derive(Clone, Copy)]
struct Continuation {
    rows: usize,
    clean: bool,
}

struct RowCandidate {
    row: LayoutRow,
    next: usize,
}

fn read_all_layouts(reader: &mut CacheReader<'_>, version: f64) -> (Vec<LayoutRow>, bool) {
    let start = reader.cursor;
    let mut recovery = Recovery::new(reader.bytes, version);
    let plan = recovery.run(start);
    let mut rows = Vec::new();
    let mut cursor = start;
    while let Some(choice) = recovery.choices.remove(&cursor) {
        cursor = choice.next;
        rows.push(choice.row);
    }
    (rows, !plan.clean)
}

struct Recovery<'a> {
    bytes: &'a [u8],
    version: f64,
    scores: HashMap<usize, Continuation>,
    choices: HashMap<usize, RowCandidate>,
    stack: Vec<RecoveryFrame>,
}

impl<'a> Recovery<'a> {
    fn new(bytes: &'a [u8], version: f64) -> Self {
        Self {
            bytes,
            version,
            scores: HashMap::new(),
            choices: HashMap::new(),
            stack: Vec::new(),
        }
    }

    fn run(&mut self, start: usize) -> Continuation {
        if let Some(&score) = self.scores.get(&start) {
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
        if let Some(cursor) = descend.take() {
            return self.descend(cursor, descend, returned);
        }
        let score = returned.take().expect("settled child continuation");
        let frame = self.stack.last_mut().expect("awaiting recovery frame");
        if let Some(next) = frame.absorb_child(score, self.bytes, self.version) {
            *descend = Some(next);
            return None;
        }
        let finished = self.stack.pop().expect("completed recovery frame");
        self.finish(finished, returned)
    }

    fn descend(
        &mut self,
        cursor: usize,
        descend: &mut Option<usize>,
        returned: &mut Option<Continuation>,
    ) -> Option<Continuation> {
        if let Some(&score) = self.scores.get(&cursor) {
            *returned = Some(score);
            return None;
        }
        let (frame, child) = RecoveryFrame::open(self.bytes, cursor, self.version);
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
        self.scores.insert(frame.cursor, frame.best_score);
        if let Some(choice) = frame.best_choice {
            self.choices.insert(frame.cursor, choice);
        }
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
    cursor: usize,
    token1: i64,
    after_header: usize,
    mode: FrameMode,
    pending: Option<RowCandidate>,
    best_score: Continuation,
    best_choice: Option<RowCandidate>,
}

impl RecoveryFrame {
    fn open(bytes: &[u8], cursor: usize, version: f64) -> (Self, Option<usize>) {
        let mut scan = CacheReader { bytes, cursor };
        let Some(token1) = scan.read_int() else {
            return (Self::leaf(bytes, cursor), None);
        };
        let after_header = scan.cursor;
        if version >= 2.0 {
            let mut probe = CacheReader {
                bytes,
                cursor: after_header,
            };
            if optional_header_present(&mut probe, token1)
                && let Some(candidate) =
                    candidate_reading(bytes, after_header, token1, version, true)
            {
                let mode = FrameMode::WaitingOptional;
                return Self::from_candidate(cursor, token1, after_header, mode, candidate);
            }
        }
        Self::open_reading(bytes, cursor, token1, after_header, version)
    }

    fn open_reading(
        bytes: &[u8],
        cursor: usize,
        token1: i64,
        after_header: usize,
        version: f64,
    ) -> (Self, Option<usize>) {
        match candidate_reading(bytes, after_header, token1, version, false) {
            Some(candidate) => Self::from_candidate(
                cursor,
                token1,
                after_header,
                FrameMode::WaitingOnly,
                candidate,
            ),
            None => (Self::leaf(bytes, cursor), None),
        }
    }

    fn from_candidate(
        cursor: usize,
        token1: i64,
        after_header: usize,
        mode: FrameMode,
        candidate: RowCandidate,
    ) -> (Self, Option<usize>) {
        let next = candidate.next;
        (
            Self::waiting(cursor, token1, after_header, mode, candidate),
            Some(next),
        )
    }

    fn waiting(
        cursor: usize,
        token1: i64,
        after_header: usize,
        mode: FrameMode,
        candidate: RowCandidate,
    ) -> Self {
        Self {
            cursor,
            token1,
            after_header,
            mode,
            pending: Some(candidate),
            best_score: Continuation {
                rows: 0,
                clean: false,
            },
            best_choice: None,
        }
    }

    fn leaf(bytes: &[u8], cursor: usize) -> Self {
        Self {
            cursor,
            token1: 0,
            after_header: cursor,
            mode: FrameMode::Done,
            pending: None,
            best_score: Continuation {
                rows: 0,
                clean: !has_tokens(bytes, cursor),
            },
            best_choice: None,
        }
    }

    fn absorb_child(&mut self, child: Continuation, bytes: &[u8], version: f64) -> Option<usize> {
        let score = Continuation {
            rows: child.rows + 1,
            clean: child.clean,
        };
        match self.mode {
            FrameMode::WaitingOptional => self.finish_optional(child, score, bytes, version),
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

    fn finish_optional(
        &mut self,
        child: Continuation,
        score: Continuation,
        bytes: &[u8],
        version: f64,
    ) -> Option<usize> {
        self.best_score = score;
        self.best_choice = self.pending.take();
        if score.clean || child.rows > 0 {
            self.mode = FrameMode::Done;
            return None;
        }
        let candidate = candidate_reading(bytes, self.after_header, self.token1, version, false)?;
        let next = candidate.next;
        self.pending = Some(candidate);
        self.mode = FrameMode::WaitingNonOptional;
        Some(next)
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
) -> Option<RowCandidate> {
    let mut scan = CacheReader { bytes, cursor };
    let (value, spec_byte) = if version < 2.0 {
        read_legacy_layout(&mut scan, token1)?
    } else {
        read_v2_layout(&mut scan, token1, version, optional)?
    };
    Some(RowCandidate {
        row: LayoutRow { value, spec_byte },
        next: scan.cursor,
    })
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
    #[cfg(test)]
    record_parse_attempt();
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
    let mut systems = Vec::new();
    for _ in 0..count {
        match read_system(reader, effective_type, version)? {
            ParsedSystem::Row(row) => systems.push(row),
            ParsedSystem::Continuation(encoded) => {
                let previous = systems.last_mut()?;
                merge_settings_into(previous, &encoded);
            }
        }
    }
    Some(systems)
}

enum ParsedSystem {
    Row(EditModeValue),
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
    encoded_settings: String,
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
    let system = reader.read_int()? as f64;
    let raw_index = reader.read_int()? as f64;
    let default_position = reader.read_int()? as f64;
    if system == -1.0 {
        return read_continuation(reader, version).map(ParsedSystem::Continuation);
    }
    let (point, relative_point, relative_to, offset_x, offset_y) =
        read_anchor_tokens(reader, version)?;
    let mut cached = CachedSystem {
        system,
        index: adjust_system_index(raw_index),
        default_position,
        point,
        relative_point,
        relative_to,
        offset_x,
        offset_y,
        encoded_settings: String::new(),
    };
    cached.encoded_settings = read_system_tail(reader, effective_type, version, &mut cached)?;
    Some(ParsedSystem::Row(build_system_info(cached)))
}

type AnchorTokens = (String, Option<String>, String, f64, f64);

fn read_anchor_tokens(reader: &mut CacheReader<'_>, version: f64) -> Option<AnchorTokens> {
    if version >= 2.0
        && crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
    {
        return read_forever_anchor(reader);
    }
    read_retail_anchor(reader)
}

fn read_retail_anchor(reader: &mut CacheReader<'_>) -> Option<AnchorTokens> {
    let point = frame_point(reader.read_int()? as f64);
    let relative_point = frame_point(reader.read_int()? as f64);
    let relative_to = reader.read_token()?.to_owned();
    if relative_to.parse::<f64>().is_ok() {
        return None;
    }
    let offset_x = reader.read_number()?;
    let offset_y = reader.read_number()?;
    Some((point, Some(relative_point), relative_to, offset_x, offset_y))
}

/// Forever (VERIFIED EM3): t4 int -> point, t5 string -> relativeTo,
/// t6/t7 floats -> offsets. The relativePoint default is UNKNOWN (Q2);
/// do not fabricate a value.
fn read_forever_anchor(reader: &mut CacheReader<'_>) -> Option<AnchorTokens> {
    let point = frame_point(reader.read_int()? as f64);
    let relative_to = reader.read_token()?.to_owned();
    if relative_to.parse::<f64>().is_ok() {
        return None;
    }
    let offset_x = reader.read_number()?;
    let offset_y = reader.read_number()?;
    Some((point, None, relative_to, offset_x, offset_y))
}

fn read_system_tail(
    reader: &mut CacheReader<'_>,
    effective_type: i64,
    version: f64,
    cached: &mut CachedSystem,
) -> Option<String> {
    read_secondary(reader, effective_type, version, cached)?;
    reader.read_token().map(str::to_owned)
}

/// Secondary token handling (Q2): the destination mapping into
/// anchorInfo2 is UNKNOWN, so consume the verified token count without
/// publishing an invented field or overwriting the primary anchor.
/// Retail v2 reads it always; Forever only when type >= 5.
fn read_secondary(
    reader: &mut CacheReader<'_>,
    effective_type: i64,
    version: f64,
    _cached: &mut CachedSystem,
) -> Option<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        if effective_type > 5 {
            return None;
        }
        if effective_type < 5 {
            return Some(());
        }
        return read_secondary_block(reader);
    }
    // PTR/Mists/Classics bytes are UNKNOWN; keep the Retail-shaped
    // v2 secondary token so the existing modeled grammar parses.
    if version >= 2.0 {
        return read_secondary_block(reader);
    }
    Some(())
}

fn read_secondary_block(reader: &mut CacheReader<'_>) -> Option<()> {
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

/// `-1` continuation (INFERRED Q2): skip anchor reads and fold its
/// settings into the previous entry. The remaining tokens are the
/// optional secondary int (v2) and the settings string. Which prefix
/// tokens the native `-1` row carries beyond system/index/default is
/// INFERRED.
fn read_continuation(reader: &mut CacheReader<'_>, version: f64) -> Option<String> {
    // Optional secondary token before the settings string (shape INFERRED;
    // present in the existing v2 fixtures on every profile).
    if version >= 2.0
        && reader
            .peek_token()
            .and_then(|t| t.parse::<i64>().ok())
            .is_some()
    {
        reader.read_int()?;
    }
    reader.read_token().map(str::to_owned)
}

fn merge_settings_into(target: &mut EditModeValue, encoded: &str) {
    let extra = decode_setting_chunks(encoded);
    let settings = target.field("settings").cloned();
    let combined = merge_setting_lists(settings, extra);
    replace_field(target, "settings", combined);
}

fn merge_setting_lists(
    existing: Option<EditModeValue>,
    extra: Vec<EditModeValue>,
) -> EditModeValue {
    let mut combined = existing
        .and_then(EditModeValue::table_values)
        .unwrap_or_default();
    for entry in extra {
        replace_or_append_setting(&mut combined, entry);
    }
    EditModeValue::array(combined)
}

fn replace_field(target: &mut EditModeValue, name: &str, value: EditModeValue) {
    let EditModeValue::Table(entries) = target else {
        return;
    };
    for (key, slot) in entries.iter_mut() {
        if matches!(key, EditModeKey::String(k) if k == name) {
            *slot = value;
            return;
        }
    }
    entries.push((EditModeKey::String(name.to_owned()), value));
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
fn decode_setting_chunks(encoded: &str) -> Vec<EditModeValue> {
    let mut settings: Vec<(f64, f64)> = Vec::new();
    for pair in encoded.as_bytes().chunks_exact(2) {
        let Some((setting, chunk)) = setting_pair(pair) else {
            continue;
        };
        apply_setting_chunk(&mut settings, setting, chunk);
    }
    settings
        .into_iter()
        .map(|(s, v)| setting_record(s, v))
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

    #[test]
    fn ambiguous_recovery_system_reads_stay_linear() {
        let blocks = 100;
        let mut text = String::from("2 0");
        for k in (0..blocks).rev() {
            text.push_str(&format!(" 4 1 {k} 0 8 1 0 4 X 0 0 3 0 0"));
        }
        reset_system_reads();
        let parsed = decode_account_cache(Some(&format!("{text}\0")));
        assert!(system_read_count() <= 2 * blocks, "bounded system scans");
        if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever {
            assert!(!parsed.missing_layouts);
            assert_eq!(parsed.layouts.len(), 4 * blocks);
            assert_eq!(layout_name(&parsed.layouts[0]), "99");
            assert_eq!(layout_name(&parsed.layouts[2]), "X");
            reset_system_reads();
            let truncated = decode_account_cache(Some(&format!("{text} 3 New 1\0")));
            assert!(truncated.missing_layouts);
            assert_eq!(truncated.layouts.len(), 4 * blocks);
            assert!(
                system_read_count() <= 2 * blocks,
                "bounded truncated recovery"
            );
        }
    }
}
