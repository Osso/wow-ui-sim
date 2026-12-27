//! What the client remembers about the choices of the player (clean-room answer 356).

use super::catalog::{ChoiceRow, OptionRow};
use super::rules::Selection;
use std::collections::BTreeMap;

const RECENT_CHOICES: usize = 6;

#[derive(Clone, Debug, Default)]
pub struct ChoiceMemory {
    last: BTreeMap<u32, u32>,
    /// Newest first.
    recent: BTreeMap<u32, Vec<u32>>,
    checked: BTreeMap<u32, bool>,
    /// The selection of a race and sex before the preview changed it.
    pub(super) preview_start: Option<((i64, i64), Selection)>,
}

impl ChoiceMemory {
    pub(super) fn remember_player_choice(&mut self, option: &OptionRow, choice: &ChoiceRow) {
        self.last.insert(option.id, choice.id);
        self.remember_recent(option.id, choice.id);
        if option.is_checkbox() {
            let first = option.choices.first().map(|row| row.id);
            self.checked.insert(option.id, first != Some(choice.id));
        }
    }

    pub(super) fn remember_recent(&mut self, option: u32, choice: u32) {
        let recent = self.recent.entry(option).or_default();
        recent.retain(|known| *known != choice);
        recent.insert(0, choice);
        recent.truncate(RECENT_CHOICES);
    }

    /// The last player choice, then the recent choices.
    pub(super) fn remembered(&self, option: u32) -> impl Iterator<Item = u32> {
        let recent = self.recent.get(&option).into_iter().flatten();
        self.last.get(&option).into_iter().chain(recent).copied()
    }

    /// `None` for an option without a remembered checkbox state.
    pub(super) fn is_checked(&self, option: u32) -> Option<bool> {
        self.checked.get(&option).copied()
    }

    pub(super) fn forget_checkboxes(&mut self) {
        self.checked.clear();
    }

    pub(super) fn forget_choices(&mut self) {
        self.last.clear();
        self.recent.clear();
        self.checked.clear();
    }
}
