//! Saved layouts, account settings and active-layout transitions.

use crate::EditModeProfile;
use crate::account_settings::{
    merge_account_settings, replace_or_append_setting, sort_account_settings,
};
use crate::decode::{decode_account_cache, parse_character_slots};
use crate::spec_bytes::{
    LayoutRow, match_spec_bytes, match_spec_bytes_indexed, visible_storage_order,
};
use crate::value::{EditModeValue, setting_record};

#[cfg(test)]
mod tests;

// EditModeManagerConstantsDocumentation.lua: Retail 490, Forever 518.
const PRESET_LAYOUT_TYPE: f64 = 0.0;

#[derive(Clone)]
pub struct EditModeCacheState {
    profile: EditModeProfile,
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
    forever_default_layout_flag: u8,
}

/// Host inputs for one cache import.
pub struct CacheLoad<'a> {
    pub account: Option<&'a str>,
    pub character: Option<&'a str>,
    pub preset_count: f64,
    pub default_settings: Vec<EditModeValue>,
    pub spec_slot: usize,
    pub rule_14: bool,
}

/// Map the player's one-based spec index to the zero-based character-cache slot.
pub fn spec_slot_for(active_spec_index: i32) -> usize {
    let slot = active_spec_index.max(1) - 1;
    if slot <= 4 { slot as usize } else { 4 }
}

impl EditModeCacheState {
    pub fn new(profile: EditModeProfile) -> Self {
        Self {
            profile,
            layouts: Vec::new(),
            pre_save_rows: Vec::new(),
            active_layout: EditModeValue::Nil,
            account_settings: None,
            character_slots: [0.0; 5],
            preset_count: 0.0,
            forever_preferred_layout: 0,
            forever_default_layout_flag: 0,
        }
    }

    /// Account first (defaults seeded, cache overwrites), then character slots
    /// select the active layout. Returns true when declared layouts are missing.
    pub fn load(&mut self, input: CacheLoad<'_>) -> bool {
        let account = decode_account_cache(input.account, self.profile);
        self.layouts = account.layouts;
        self.pre_save_rows.clear();
        self.account_settings = Some(merge_account_settings(
            account.settings,
            input.default_settings,
        ));
        self.character_slots = parse_character_slots(input.character);
        self.reset_retail_file_slots();
        self.preset_count = input.preset_count;
        self.refresh_active_layout(input.spec_slot, input.rule_14);
        account.missing_layouts
    }

    /// INFERRED: an unknown setting is created.
    pub fn set_account_setting(&mut self, setting: f64, value: f64, defaults: Vec<EditModeValue>) {
        let mut settings = self.account_settings(defaults);
        replace_or_append_setting(&mut settings, setting_record(setting, value));
        sort_account_settings(&mut settings);
        self.account_settings = Some(settings);
    }

    /// Validate the selection, then return the visible layouts and active index.
    pub fn published_layouts(&mut self, spec_slot: usize, rule_14: bool) -> EditModeValue {
        self.validate_active_on_read(spec_slot, rule_14);
        let active = self.initial_active_layout();
        let layouts = EditModeValue::array(self.visible_layouts(rule_14));
        EditModeValue::object([("layouts", layouts), ("activeLayout", active)])
    }

    /// Returns false when the index names no visible custom layout.
    pub fn accept_added_layout(&mut self, added: f64, activate: bool, rule_14: bool) -> bool {
        let presets = self.preset_count();
        let first = presets + 1.0;
        let end = presets + self.visible_layout_count(rule_14) as f64;
        if !(first..=end).contains(&added) {
            return false;
        }
        if activate {
            self.active_layout = EditModeValue::Number(added);
        }
        true
    }

    /// INFERRED: deleting the active layout selects the first preset. Deleting an
    /// earlier layout preserves active identity by shifting its one-based index.
    /// Returns false when the index was not a custom layout before the deletion.
    pub fn delete_layout(&mut self, deleted: f64, rule_14: bool) -> bool {
        let presets = self.preset_count();
        let end = presets + self.layouts.len() as f64;
        if deleted <= presets || deleted > end + 1.0 {
            return false;
        }
        self.preserve_deleted_row_bytes((deleted - presets) as usize, rule_14);
        let active = self.current_active();
        // PRESERVATION (base shim additions): deleting the active custom row
        // selects index 1 (first preset), not the Q7 unset sentinel 0.
        let next = if active == deleted {
            1.0
        } else if active > deleted {
            active - 1.0
        } else {
            active
        };
        self.active_layout = EditModeValue::Number(next);
        self.shift_deleted_slots(deleted);
        true
    }

    /// Vendor DeleteLayout removes the row and shifts higher indices.
    fn shift_deleted_slots(&mut self, deleted: f64) {
        for slot in &mut self.character_slots {
            if *slot == deleted {
                *slot = 0.0;
            } else if *slot > deleted {
                *slot -= 1.0;
            }
        }
    }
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

    pub fn account_settings(&mut self, defaults: Vec<EditModeValue>) -> Vec<EditModeValue> {
        self.account_settings.get_or_insert(defaults).clone()
    }

    /// VERIFIED (Q10): slot `spec_slot` wins; `spec_slot == 4` or a `-1`
    /// slot writes all five; otherwise only that slot (and `-1` slots).
    pub fn set_active_layout(&mut self, index: f64, rule_14: bool, spec_slot: usize) {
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

    fn visible_layout_count(&self, rule_14: bool) -> usize {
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
        } else {
            self.profile.preset_count()
        }
    }

    /// VERIFIED Q8: 2 when the global flag byte is 1, otherwise the
    /// manager's +0x72 byte. Writers for either input are UNKNOWN.
    pub fn default_layout_number(&self) -> f64 {
        if self.forever_default_layout_flag == 1 {
            2.0
        } else {
            f64::from(self.forever_preferred_layout)
        }
    }

    /// Test-only Rust fixture seed for the two shared default-layout
    /// inputs; no Lua-visible setter or native host writer is modeled.
    pub fn seed_default_layout_fixture(&mut self, preferred: u8, flag: u8) {
        self.forever_preferred_layout = preferred;
        self.forever_default_layout_flag = flag;
    }

    fn live_max_index(&self, rule_14: bool) -> f64 {
        self.preset_count() + self.visible_layout_count(rule_14) as f64
    }

    fn forever_row_missing(&self, value: f64, rule_14: bool) -> bool {
        let presets = self.preset_count();
        self.profile == EditModeProfile::WowForever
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
        if self.profile == EditModeProfile::WowForever {
            self.forever_refreshed(spec_slot, selected, rule_14)
        } else {
            selected
        }
    }

    /// Re-read the current spec slot, validate it against the live visible
    /// list, and publish the profile-specific result.
    pub fn refresh_active_layout(&mut self, spec_slot: usize, rule_14: bool) {
        let stored = self.character_slots[spec_slot];
        let selected = self.clear_out_of_range(spec_slot, stored, rule_14);
        let active = self.effective_active(spec_slot, selected, rule_14);
        self.active_layout = EditModeValue::Number(active);
    }

    /// Validate the current selection on every GetLayouts read. This
    /// clears an out-of-range spec slot and applies Forever Q3 row checks.
    fn validate_active_on_read(&mut self, spec_slot: usize, rule_14: bool) {
        let active = self.initial_active_layout().number().unwrap_or(0.0);
        let selected = self.clear_out_of_range(spec_slot, active, rule_14);
        let published = self.effective_active(spec_slot, selected, rule_14);
        self.active_layout = EditModeValue::Number(published);
    }

    fn reset_retail_file_slots(&mut self) {
        if self.profile != EditModeProfile::Retail {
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

impl EditModeCacheState {
    pub fn save_layouts(&mut self, save_info: EditModeValue) {
        let values = save_info
            .field("layouts")
            .cloned()
            .and_then(EditModeValue::table_values)
            .unwrap_or_default();
        let saved: Vec<_> = values
            .into_iter()
            .filter(|row| row.layout_type() != Some(PRESET_LAYOUT_TYPE))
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
        let active = save_info
            .field("activeLayout")
            .cloned()
            .filter(|value| !matches!(value, EditModeValue::Nil | EditModeValue::Boolean(false)))
            .unwrap_or_else(|| self.initial_active_layout());
        self.active_layout = active;
    }

    /// Preserve a surviving row occurrence across DeleteLayout: the shipped
    /// manager saves after table.remove, then calls OnLayoutDeleted(index).
    /// The index addresses the prior visible order, not storage order.
    fn preserve_deleted_row_bytes(&mut self, deleted_custom_index: usize, rule_14: bool) {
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
