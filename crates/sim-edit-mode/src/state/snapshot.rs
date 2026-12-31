//! Server state that the ServerSnapshot addon captured from the public Edit Mode API.
//! A cache file has more data than the API, so a capture only fills what no file gave.

use super::copies::is_character_row;
use super::{EditModeCacheState, LayoutContext};
use crate::account_settings::merge_account_settings;
use crate::spec_bytes::LayoutRow;
use crate::value::EditModeValue;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayoutSnapshot {
    layouts: Vec<EditModeValue>,
    layout_names: Vec<String>,
    account_settings: Vec<EditModeValue>,
    active_layout: Option<f64>,
    active_name: Option<String>,
}

/// The cache files that the session does not have.
#[derive(Clone, Copy, Debug, Default)]
pub struct AbsentCaches {
    pub account: bool,
    pub character: bool,
}

impl LayoutSnapshot {
    /// The `editMode` table of a capture. An older capture has only the names.
    pub fn from_capture(capture: &EditModeValue) -> Self {
        Self {
            layouts: list(capture, "layouts"),
            layout_names: list(capture, "layoutNames")
                .iter()
                .filter_map(|name| name.text().map(str::to_owned))
                .collect(),
            account_settings: list(capture, "accountSettings"),
            active_layout: capture
                .field("activeLayout")
                .and_then(EditModeValue::number),
            active_name: capture
                .field("activeLayoutName")
                .and_then(EditModeValue::text)
                .map(str::to_owned),
        }
    }

    pub fn active_name(&self) -> Option<&str> {
        self.active_name.as_deref()
    }
}

fn list(capture: &EditModeValue, name: &str) -> Vec<EditModeValue> {
    let values = capture.field(name).cloned();
    values
        .and_then(EditModeValue::table_values)
        .unwrap_or_default()
}

impl EditModeCacheState {
    /// Returns false when the captured active layout is not in the list.
    pub fn apply_snapshot(
        &mut self,
        snapshot: &LayoutSnapshot,
        absent: AbsentCaches,
        default_settings: Vec<EditModeValue>,
        context: LayoutContext,
    ) -> bool {
        let rows: Vec<LayoutRow> = self
            .accepted_layouts(snapshot.layouts.clone())
            .into_iter()
            .map(|value| LayoutRow {
                value,
                spec_byte: 0.0,
            })
            .collect();
        let (character, account): (Vec<_>, Vec<_>) = rows.into_iter().partition(is_character_row);
        if absent.account {
            self.replace_rows_of_kind(false, account);
            let settings = snapshot.account_settings.clone();
            self.account_settings = Some(merge_account_settings(settings, default_settings));
        }
        if absent.character {
            self.replace_rows_of_kind(true, character);
        }
        self.select_captured_layout(snapshot, context)
    }

    fn select_captured_layout(
        &mut self,
        snapshot: &LayoutSnapshot,
        context: LayoutContext,
    ) -> bool {
        let Some(name) = snapshot.active_name() else {
            return true;
        };
        let index = self
            .saved_layout_index(name, context.rule_14)
            .or_else(|| self.captured_preset_index(snapshot, name));
        if let Some(index) = index {
            self.set_active_layout(index, context);
        }
        index.is_some()
    }

    /// One-based index in the combined list: presets, then the saved layouts.
    fn saved_layout_index(&self, name: &str, rule_14: bool) -> Option<f64> {
        let position = self.visible_rows(rule_14).iter().position(|row| {
            let layout_name = row.value.field("layoutName");
            layout_name.and_then(EditModeValue::text) == Some(name)
        })?;
        Some(f64::from(self.preset_count()) + position as f64 + 1.0)
    }

    /// The name of a preset is localized, so its index selects it.
    fn captured_preset_index(&self, snapshot: &LayoutSnapshot, name: &str) -> Option<f64> {
        let is_saved = snapshot.layout_names.iter().any(|saved| saved == name);
        snapshot
            .active_layout
            .filter(|index| !is_saved && (1.0..=f64::from(self.preset_count())).contains(index))
    }
}

#[cfg(test)]
mod tests;
