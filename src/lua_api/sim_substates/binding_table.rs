//! The key records of the normal bindings, their one setter and the saved sets.

use super::Keybindings;
use std::collections::HashSet;

/// The stored value of an unbound key.
const NONE: &str = "NONE";

/// The set key records. A key without one has its default.
#[derive(Debug, Default, Clone)]
pub(crate) struct BindingTable {
    /// Bound keys with their command, oldest first. At most two keys per command.
    pub base: Vec<(String, String)>,
    /// Keys that no default reaches: unbound keys and the shadows of taken defaults.
    pub unbound: HashSet<String>,
    /// Keys whose native default flag is clear. Only the setter changes it (request 185).
    pub modified: HashSet<String>,
}

impl BindingTable {
    fn write(&mut self, key: &str, command: &str) {
        self.base.retain(|(bound, _)| bound != key);
        if command == NONE {
            self.unbound.insert(key.to_string());
        } else {
            self.unbound.remove(key);
            self.base.push((key.to_string(), command.to_string()));
        }
    }

    fn set_default_flag(&mut self, key: &str, is_default: bool) {
        if is_default {
            self.modified.remove(key);
        } else {
            self.modified.insert(key.to_string());
        }
    }

    /// Take the command from `key`, which then has no record.
    fn vacate(&mut self, key: &str) {
        self.base.retain(|(bound, _)| bound != key);
        self.unbound.insert(key.to_string());
        self.modified.remove(key);
    }
}

impl Keybindings {
    /// Whether `command` unbinds a key: missing, empty or `NONE` in any case. The client stores
    /// `NONE` as the value of the key (VERIFIED, request 185).
    pub(crate) fn unbinds(command: &str) -> bool {
        command.is_empty() || command.eq_ignore_ascii_case(NONE)
    }

    /// Bind `key` to `action`, or unbind it (`unbinds`). A third key of one command evicts its
    /// oldest key (WoW's 2-keys-per-action limit). The default flag follows request 185 part 4:
    /// a write of the default command sets it, any other write clears it, and the command that
    /// the key already has is not written again but clears it.
    pub fn set(&mut self, key: &str, action: &str) {
        let command = if Self::unbinds(action) { NONE } else { action };
        if self.stored_command(key) == Some(command) {
            self.table.set_default_flag(key, false);
            return;
        }
        let is_default = self.default_command(key) == Some(command);
        self.table.write(key, command);
        self.table.set_default_flag(key, is_default);
        if let [oldest, _, _, ..] = self.keys_held_by(command).as_slice() {
            self.table.vacate(oldest);
        }
    }

    /// The value of the record of `key`: its command or `NONE`. `None` for a key without one.
    fn stored_command(&self, key: &str) -> Option<&str> {
        self.stored_command_in(&self.table, key)
    }

    fn stored_command_in<'a>(&'a self, table: &'a BindingTable, key: &str) -> Option<&'a str> {
        let set = table.base.iter().find(|(bound, _)| bound == key);
        if let Some((_, command)) = set {
            return Some(command);
        }
        if table.unbound.contains(key) {
            // Without the flag change, the entry is only the shadow of a default.
            return table.modified.contains(key).then_some(NONE);
        }
        self.default_command(key)
    }

    fn default_command(&self, key: &str) -> Option<&str> {
        self.default_keys()
            .find(|(default, _)| *default == key)
            .map(|(_, command)| command)
    }

    /// Whether `key` takes the undeclared `command`: the key has its default flag, or has
    /// `command` already. A key without a record has no flag to clear. VERIFIED (request 182
    /// part A and request 185).
    pub(crate) fn accepts_undeclared(&self, key: &str, command: &str) -> bool {
        !self.table.modified.contains(key) || self.stored_command(key) == Some(command)
    }

    pub(crate) fn commit_working(&mut self) {
        self.committed.clone_from(&self.table);
    }

    pub(crate) fn restore_committed(&mut self) {
        self.table.clone_from(&self.committed);
    }

    /// Load the saved set that is current.
    pub(crate) fn restore_saved_set(&mut self) {
        let saved = self.saved_table().clone();
        self.table = saved;
    }

    /// Give `key` the record of the current saved set, if that set has one.
    pub(crate) fn apply_saved_record(&mut self, key: &str) {
        let saved = self.saved_table();
        let has_record =
            saved.modified.contains(key) || saved.base.iter().any(|(bound, _)| bound == key);
        let is_default = !saved.modified.contains(key);
        let command = self.stored_command_in(saved, key).map(str::to_string);
        if let Some(command) = command.filter(|_| has_record) {
            self.set(key, &command);
            self.table.set_default_flag(key, is_default);
        }
    }

    /// The saved set that is current: of the character, if it has one, else of the account.
    fn saved_table(&self) -> &BindingTable {
        #[cfg(feature = "client-wrath")]
        if let Some(character) = &self.character {
            return character;
        }
        &self.committed
    }
}

#[cfg(feature = "client-wrath")]
impl Keybindings {
    pub(crate) fn has_character_set(&self) -> bool {
        self.character.is_some()
    }

    pub(crate) fn save_character(&mut self) {
        self.character = Some(self.table.clone());
    }

    pub(crate) fn delete_character(&mut self) {
        self.character = None;
    }
}
