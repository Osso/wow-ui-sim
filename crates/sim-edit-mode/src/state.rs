//! Saved layouts, account settings and active-layout transitions.

use crate::EditModeProfile;
use crate::account_settings::{
    merge_account_settings, replace_or_append_setting, sort_account_settings,
};
use crate::decode::{ParsedAccount, ParsedCharacter, decode_account_file, decode_character_file};
use crate::spec_bytes::{LayoutRow, match_spec_bytes, visible_storage_order};
use crate::value::{EditModeValue, setting_record};

mod copies;
mod snapshot;
#[cfg(test)]
mod tests;

pub use copies::{EditModeAccountCopy, EditModeCharacterCopy};
pub use snapshot::{AbsentCaches, LayoutSnapshot};

// EditModeManagerConstantsDocumentation.lua: Retail 490, Forever 518.
pub(crate) const ACCOUNT_LAYOUT_TYPE: f64 = 1.0;
pub(crate) const CHARACTER_LAYOUT_TYPE: f64 = 2.0;
/// Constants.EditModeConsts.EditModeMaxLayoutsPerType.
const MAX_LAYOUTS_PER_TYPE: usize = 5;
/// VERIFIED (item 55d): every specialization starts here.
pub(crate) const UNSET_SLOT: i32 = -1;
/// Forever and PTR insert the Gamepad preset third.
const GAMEPAD_PRESET_SLOT: i32 = 2;

#[derive(Clone)]
pub struct EditModeCacheState {
    profile: EditModeProfile,
    layouts: Vec<LayoutRow>,
    pre_save_rows: Vec<LayoutRow>,
    account_settings: Option<Vec<EditModeValue>>,
    /// Native 0-based layout index per specialization, -1 when unset. Lua sees
    /// slot + 1 (VERIFIED item 55); only the Lua-facing methods convert.
    character_slots: [i32; 5],
    /// Forever and PTR slots for the gamepad interface. Character files before
    /// version 5 leave them unset (item 67b).
    gamepad_slots: [i32; 5],
    /// False after an account file that was not fully read: a slot can then name a
    /// layout that is not in `layouts`.
    all_layouts_known: bool,
    preset_count: f64,
    /// Forever and PTR manager +0x72 byte, 0-based; the experience preset sets it to 1
    /// (item 55). Static startup is 0 and no host writer is modeled.
    preferred_layout: u8,
    /// VERIFIED (item 62a): set at the start and by an imported layout; the next
    /// published event reports it as reconcileLayouts and clears it. A UI reload
    /// keeps it. VERIFIED on PTR and Mists for the first event (item 66c);
    /// INFERRED: Era and Anniversary follow Mists.
    reconcile_pending: bool,
}

/// The text of one file, `None` without a file, or why the host cannot read it.
pub type CacheText<'a> = Result<Option<&'a str>, String>;

/// Host inputs for one cache import.
pub struct CacheLoad<'a> {
    pub account: CacheText<'a>,
    pub character: CacheText<'a>,
    pub preset_count: f64,
    pub default_settings: Vec<EditModeValue>,
}

/// Why a file was skipped or read in part; `None` for a complete or absent file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ImportProblems {
    pub account: Option<String>,
    pub character: Option<String>,
}

/// Host inputs that choose the selection slot and the visible rows.
#[derive(Clone, Copy, Default)]
pub struct LayoutContext {
    /// One-based player specialization; below 1 when none is active.
    pub spec_index: i32,
    /// InputDeviceInterfaceStyle selects the gamepad interface.
    pub gamepad: bool,
    /// Game rule 14 (CharacterlessLogin) is active, which hides Character layouts.
    pub rule_14: bool,
}

impl LayoutContext {
    fn has_specialization(self) -> bool {
        (1..=5).contains(&self.spec_index)
    }
}

/// Map the player's one-based spec index to the zero-based character-cache slot.
fn spec_slot_for(active_spec_index: i32) -> usize {
    let slot = active_spec_index.max(1) - 1;
    if slot <= 4 { slot as usize } else { 4 }
}

/// The 0-based slot of a one-based Lua layout index.
fn lua_index_to_slot(index: f64) -> Option<i32> {
    let valid = index.fract() == 0.0 && (0.0..=f64::from(i32::MAX)).contains(&index);
    valid.then(|| index as i32 - 1)
}

impl EditModeCacheState {
    pub fn new(profile: EditModeProfile) -> Self {
        Self {
            profile,
            layouts: Vec::new(),
            pre_save_rows: Vec::new(),
            account_settings: None,
            character_slots: [UNSET_SLOT; 5],
            gamepad_slots: [UNSET_SLOT; 5],
            all_layouts_known: true,
            preset_count: 0.0,
            preferred_layout: 0,
            reconcile_pending: true,
        }
    }

    /// An imported layout asks the next published event for reconciliation.
    pub fn request_reconcile(&mut self) {
        self.reconcile_pending = true;
    }

    /// The reconcileLayouts argument of the event that is published now.
    pub fn take_reconcile(&mut self) -> bool {
        std::mem::take(&mut self.reconcile_pending)
    }

    /// Account first (defaults seeded, cache overwrites), then the character file.
    pub fn load(&mut self, input: CacheLoad<'_>) -> ImportProblems {
        let account = match input.account {
            Ok(text) => decode_account_file(text, self.profile),
            Err(problem) => ParsedAccount::skipped(problem),
        };
        let character = match input.character {
            Ok(text) => decode_character_file(text, self.profile),
            Err(problem) => ParsedCharacter::skipped(problem),
        };
        self.all_layouts_known = account.problem.is_none();
        self.layouts = account.layouts;
        self.layouts.extend(character.layouts);
        self.pre_save_rows.clear();
        self.account_settings = Some(merge_account_settings(
            account.settings,
            input.default_settings,
        ));
        self.character_slots = character.slots;
        self.gamepad_slots = character.gamepad_slots;
        self.reset_file_slots_without_layout();
        self.preset_count = input.preset_count;
        ImportProblems {
            account: account.problem,
            character: character.problem,
        }
    }

    /// INFERRED: an unknown setting is created.
    pub fn set_account_setting(&mut self, setting: f64, value: f64, defaults: Vec<EditModeValue>) {
        let mut settings = self.account_settings(defaults);
        replace_or_append_setting(&mut settings, setting_record(setting, value));
        sort_account_settings(&mut settings);
        self.account_settings = Some(settings);
    }

    /// The visible saved layouts and the one-based active index.
    pub fn published_layouts(&self, context: LayoutContext) -> EditModeValue {
        let active = f64::from(self.active_slot(context) + 1);
        let layouts = EditModeValue::array(self.visible_layouts(context.rule_14));
        EditModeValue::object([
            ("layouts", layouts),
            ("activeLayout", EditModeValue::Number(active)),
        ])
    }

    /// VERIFIED (item 56e): slots at or after the new layout shift up.
    /// INFERRED: activation then selects it like SetActiveLayout.
    /// Returns false when the index names no visible custom layout.
    pub fn accept_added_layout(
        &mut self,
        added: f64,
        activate: bool,
        context: LayoutContext,
    ) -> bool {
        let Some(added) = lua_index_to_slot(added)
            .filter(|slot| (self.preset_count()..self.slot_count(context.rule_14)).contains(slot))
        else {
            return false;
        };
        for slot in self.all_slots_mut() {
            if *slot >= added {
                *slot += 1;
            }
        }
        if activate {
            self.write_slot(added, context);
        }
        true
    }

    /// Returns false when the index was not a custom layout before the deletion.
    pub fn delete_layout(&mut self, deleted: f64, rule_14: bool) -> bool {
        let presets = self.preset_count();
        // The manager saves before this call, so one more row was visible.
        let end = self.slot_count(rule_14) + 1;
        let Some(deleted) = lua_index_to_slot(deleted).filter(|slot| (presets..end).contains(slot))
        else {
            return false;
        };
        self.preserve_deleted_row_bytes((deleted - presets) as usize, rule_14);
        self.shift_deleted_slots(deleted);
        true
    }

    fn all_slots_mut(&mut self) -> impl Iterator<Item = &mut i32> {
        self.character_slots
            .iter_mut()
            .chain(&mut self.gamepad_slots)
    }

    /// VERIFIED (item 56e): the deleted slot becomes 0, greater slots shift down.
    fn shift_deleted_slots(&mut self, deleted: i32) {
        for slot in self.all_slots_mut() {
            if *slot == deleted {
                *slot = 0;
            } else if *slot > deleted {
                *slot -= 1;
            }
        }
    }
}

impl EditModeCacheState {
    pub fn account_settings(&mut self, defaults: Vec<EditModeValue>) -> Vec<EditModeValue> {
        self.account_settings.get_or_insert(defaults).clone()
    }

    /// One-based Lua index. 0, an index above the last layout and the active
    /// index leave the slots unchanged (VERIFIED item 56d).
    pub fn set_active_layout(&mut self, index: f64, context: LayoutContext) {
        let accepted = lua_index_to_slot(index).filter(|slot| {
            (0..self.slot_count(context.rule_14)).contains(slot)
                && *slot != self.compared_slot(context)
        });
        if let Some(slot) = accepted {
            self.write_slot(slot, context);
        }
    }

    /// The slot that the setter treats as already active; an equal slot writes nothing.
    /// VERIFIED (items 65, 66c, 67a).
    fn compared_slot(&self, context: LayoutContext) -> i32 {
        if !self.profile.selection_rules().per_interface_style {
            return self.active_slot(context);
        }
        match self.stored_slot(context) {
            UNSET_SLOT => self.default_slot(context.gamepad),
            stored => stored,
        }
    }

    /// VERIFIED (Q10, item 65): specialization 5 writes all five slots; the others
    /// write their own and every unset slot. An index outside 1..=5 writes nothing:
    /// VERIFIED on Retail (item 65) and below 1 on Forever (item 61), otherwise
    /// INFERRED.
    fn write_slot(&mut self, value: i32, context: LayoutContext) {
        if !context.has_specialization() {
            return;
        }
        let spec_slot = spec_slot_for(context.spec_index);
        let slots = self.slots_mut(context.gamepad);
        for (index, slot) in slots.iter_mut().enumerate() {
            if spec_slot == 4 || index == spec_slot || *slot == UNSET_SLOT {
                *slot = value;
            }
        }
    }

    fn visible_layout_count(&self, rule_14: bool) -> usize {
        self.layouts
            .iter()
            .filter(|row| !rule_14 || row.value.layout_type() != Some(CHARACTER_LAYOUT_TYPE))
            .count()
    }

    fn preset_count(&self) -> i32 {
        if self.preset_count > 0.0 {
            self.preset_count as i32
        } else {
            self.profile.preset_count() as i32
        }
    }

    /// Presets plus visible saved layouts.
    fn slot_count(&self, rule_14: bool) -> i32 {
        self.preset_count() + self.visible_layout_count(rule_14) as i32
    }

    /// 0-based default. INFERRED: the flag byte of Q8 is the interface style
    /// that selects the same default in GetLayouts (item 55).
    pub fn default_layout_number(&self, gamepad: bool) -> f64 {
        f64::from(self.default_slot(gamepad))
    }

    fn default_slot(&self, gamepad: bool) -> i32 {
        let rules = self.profile.selection_rules();
        match (rules.per_interface_style, gamepad) {
            (false, _) => rules.default_slot,
            (true, true) => GAMEPAD_PRESET_SLOT,
            (true, false) => i32::from(self.preferred_layout),
        }
    }

    /// Test-only Rust fixture seed for the experience-preset choice; no native
    /// writer is modeled.
    pub fn seed_default_layout_fixture(&mut self, preferred: u8) {
        self.preferred_layout = preferred;
    }

    fn slots_mut(&mut self, gamepad: bool) -> &mut [i32; 5] {
        if gamepad && self.profile.selection_rules().per_interface_style {
            &mut self.gamepad_slots
        } else {
            &mut self.character_slots
        }
    }

    fn stored_slot(&self, context: LayoutContext) -> i32 {
        let per_style = self.profile.selection_rules().per_interface_style;
        let slots = if context.gamepad && per_style {
            &self.gamepad_slots
        } else {
            &self.character_slots
        };
        slots[spec_slot_for(context.spec_index)]
    }

    /// Published 0-based layout. The stored slot does not change.
    fn active_slot(&self, context: LayoutContext) -> i32 {
        let rules = self.profile.selection_rules();
        if !context.has_specialization()
            && let Some(slot) = rules.without_specialization
        {
            let gamepad = rules.per_interface_style && context.gamepad;
            return if gamepad { GAMEPAD_PRESET_SLOT } else { slot };
        }
        let slot = self.stored_slot(context);
        if self.names_a_published_layout(slot, context) {
            slot
        } else {
            self.default_slot(context.gamepad)
        }
    }

    /// VERIFIED (items 61, 66c): with a bank per interface style, the gamepad
    /// interface accepts only gamepad rows, the other interface only the first
    /// two presets and its own rows.
    fn names_a_published_layout(&self, slot: i32, context: LayoutContext) -> bool {
        if !self.profile.selection_rules().per_interface_style {
            return (0..self.slot_count(context.rule_14)).contains(&slot);
        }
        let gamepad = context.gamepad;
        match slot {
            0 | 1 => !gamepad,
            3.. => self
                .visible_rows(context.rule_14)
                .get((slot - 3) as usize)
                .is_some_and(|row| row.interface_style() == f64::from(u8::from(gamepad))),
            _ => false,
        }
    }

    /// VERIFIED (item 68): Retail stores 0 and Mists 1, which is the default of the client.
    /// The clients with three presets keep the slot.
    fn reset_file_slots_without_layout(&mut self) {
        let rules = self.profile.selection_rules();
        if rules.per_interface_style || !self.all_layouts_known {
            return;
        }
        let end = 2 + self.layouts.len() as i32;
        for slot in &mut self.character_slots {
            if *slot >= end {
                *slot = rules.default_slot;
            }
        }
    }

    fn visible_rows(&self, rule_14: bool) -> Vec<&LayoutRow> {
        let mut rows: Vec<&LayoutRow> = self
            .layouts
            .iter()
            .filter(|row| row.value.layout_type() != Some(CHARACTER_LAYOUT_TYPE))
            .collect();
        if !rule_14 {
            rows.extend(
                self.layouts
                    .iter()
                    .filter(|row| row.value.layout_type() == Some(CHARACTER_LAYOUT_TYPE)),
            );
        }
        rows
    }

    /// VERIFIED (item 70a): Account rows first, then the Character rows unless game
    /// rule 14 is active. Stored order is the decode
    /// order; the visible order groups type 1 before type 2 (stable).
    fn visible_layouts(&self, rule_14: bool) -> Vec<EditModeValue> {
        self.visible_rows(rule_14)
            .into_iter()
            .map(|row| row.value.clone())
            .collect()
    }
}

impl EditModeCacheState {
    /// VERIFIED (item 70b): the rows from Lua replace both lists, so a Character row that
    /// is not in the table is deleted. This moves no slot and does not apply `activeLayout`
    /// (items 56e, 70b).
    pub fn save_layouts(&mut self, save_info: EditModeValue) {
        let values = save_info
            .field("layouts")
            .cloned()
            .and_then(EditModeValue::table_values)
            .unwrap_or_default();
        let saved = self.accepted_layouts(values);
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
    }

    /// Account and Character rows with their valid systems. VERIFIED (item 70b): the
    /// client keeps the first five of each type.
    fn accepted_layouts(&self, values: Vec<EditModeValue>) -> Vec<EditModeValue> {
        let mut free = [MAX_LAYOUTS_PER_TYPE; 2];
        let mut accepted = Vec::new();
        for mut value in values {
            let free = match value.layout_type() {
                Some(ACCOUNT_LAYOUT_TYPE) => &mut free[0],
                Some(CHARACTER_LAYOUT_TYPE) => &mut free[1],
                _ => continue,
            };
            if *free == 0 {
                continue;
            }
            *free -= 1;
            if let Some(systems) = value.field_mut("systems") {
                let rows = std::mem::replace(systems, EditModeValue::Nil).table_values();
                *systems = self.profile.accepted_systems(rows.unwrap_or_default());
            }
            accepted.push(value);
        }
        accepted
    }

    /// Preserve a surviving row occurrence across DeleteLayout: the shipped
    /// manager saves after table.remove, then calls OnLayoutDeleted(index).
    /// `visible_index` is 0-based and addresses the prior visible order, not
    /// storage order.
    fn preserve_deleted_row_bytes(&mut self, visible_index: usize, rule_14: bool) {
        let previous = std::mem::take(&mut self.pre_save_rows);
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
        let values: Vec<_> = self.layouts.iter().map(|row| row.value.clone()).collect();
        let bytes = match_spec_bytes(existing, &values);
        for (row, byte) in self.layouts.iter_mut().zip(bytes) {
            row.spec_byte = byte;
        }
    }
}
