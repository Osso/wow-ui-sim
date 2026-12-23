//! The parts of the state that a host keeps between sessions.

use serde::{Deserialize, Serialize};

use super::{CHARACTER_LAYOUT_TYPE, EditModeCacheState};
use crate::account_settings::merge_account_settings;
use crate::spec_bytes::LayoutRow;
use crate::value::EditModeValue;

/// Account layouts and account settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EditModeAccountCopy {
    layouts: Vec<LayoutRow>,
    settings: Vec<EditModeValue>,
}

/// Raw layout slots (-1 when unset) and Character layouts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EditModeCharacterCopy {
    slots: [i32; 5],
    gamepad_slots: [i32; 5],
    layouts: Vec<LayoutRow>,
}

pub(super) fn is_character_row(row: &LayoutRow) -> bool {
    row.value.layout_type() == Some(CHARACTER_LAYOUT_TYPE)
}

impl EditModeCacheState {
    pub fn account_copy(&self) -> EditModeAccountCopy {
        EditModeAccountCopy {
            layouts: self.rows_of_kind(false),
            settings: self.account_settings.clone().unwrap_or_default(),
        }
    }

    /// False when an account file was not fully read and no copy replaced it. The
    /// slots then belong to a list that a later start does not have.
    pub fn knows_all_layouts(&self) -> bool {
        self.all_layouts_known
    }

    pub fn character_copy(&self) -> EditModeCharacterCopy {
        EditModeCharacterCopy {
            slots: self.character_slots,
            gamepad_slots: self.gamepad_slots,
            layouts: self.rows_of_kind(true),
        }
    }

    /// Replace the imported parts that have a copy. Settings that a copy does
    /// not name keep their imported value.
    pub fn apply_copies(
        &mut self,
        account: Option<EditModeAccountCopy>,
        character: Option<EditModeCharacterCopy>,
    ) {
        if let Some(account) = account {
            self.replace_rows_of_kind(false, account.layouts);
            self.all_layouts_known = true;
            let imported = self.account_settings.take().unwrap_or_default();
            self.account_settings = Some(merge_account_settings(account.settings, imported));
        }
        if let Some(character) = character {
            self.replace_rows_of_kind(true, character.layouts);
            self.character_slots = character.slots;
            self.gamepad_slots = character.gamepad_slots;
        }
        self.reset_file_slots_without_layout();
    }

    fn rows_of_kind(&self, character: bool) -> Vec<LayoutRow> {
        self.layouts
            .iter()
            .filter(|row| is_character_row(row) == character)
            .cloned()
            .collect()
    }

    fn replace_rows_of_kind(&mut self, character: bool, rows: Vec<LayoutRow>) {
        self.layouts
            .retain(|row| is_character_row(row) != character);
        self.layouts.extend(rows);
    }
}
