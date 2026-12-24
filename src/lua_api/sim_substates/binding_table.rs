//! The key records of the normal bindings, their one setter and the saved sets.
//!
//! A saved set is the lines of its `bindings-cache.wtf` file. The client requests
//! the sets after the loader has read the binding files: each set is a copy of
//! the default table with its lines applied, and the current set is then copied
//! into the active table (answer 189).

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

/// One saved set: the lines of its file and the table that they give.
#[derive(Debug, Default, Clone)]
pub(crate) struct SavedSet {
    /// `(key, command)` of each `bind` line, in file order.
    lines: Vec<(String, String)>,
    table: BindingTable,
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

    /// Save the active bindings as the account set.
    pub(crate) fn commit_working(&mut self) {
        self.committed = self.active_as_saved_set();
    }

    pub(crate) fn restore_committed(&mut self) {
        self.table.clone_from(&self.committed.table);
    }

    /// Load the saved set that is current.
    pub(crate) fn restore_saved_set(&mut self) {
        let saved = self.saved_set().table.clone();
        self.table = saved;
    }

    /// Take the lines of the account file and load the saved sets.
    pub(crate) fn import_account_lines(&mut self, lines: Vec<(String, String)>) {
        self.committed.lines = lines;
        self.load_saved_sets();
    }

    /// Build each saved set from a copy of the default table and its lines, then
    /// copy the current set into the active table. A set without lines is not
    /// copied, so the keys of the binding files stay. The simulator does not read
    /// `WTF\DefaultBindings.wtf`.
    pub(crate) fn load_saved_sets(&mut self) {
        let lines = self.committed.lines.clone();
        self.committed.table = self.table_of(&lines);
        #[cfg(feature = "client-wrath")]
        if let Some(lines) = self.character.as_ref().map(|set| set.lines.clone()) {
            let table = self.table_of(&lines);
            self.character = Some(SavedSet { lines, table });
        }
        if !self.saved_set().lines.is_empty() {
            self.restore_saved_set();
        }
    }

    /// The client clears its binding tables with the UI. The lines are in the
    /// files and stay.
    pub(crate) fn reset_tables(&mut self) {
        self.table = Default::default();
        self.committed.table = Default::default();
        #[cfg(feature = "client-wrath")]
        if let Some(character) = &mut self.character {
            character.table = Default::default();
        }
    }

    /// A copy of the default table with `lines` applied. The active table is not
    /// changed.
    fn table_of(&mut self, lines: &[(String, String)]) -> BindingTable {
        let active = std::mem::take(&mut self.table);
        for (key, command) in lines {
            self.set(key, command);
        }
        self.order_by_records();
        std::mem::replace(&mut self.table, active)
    }

    /// A copied table holds every record: those of the default table in its
    /// order, then the new keys. `GetBindingKey` follows that order (answer 189).
    fn order_by_records(&mut self) {
        let mut records: Vec<(String, String)> = self
            .bindings()
            .map(|(key, command)| (key.to_string(), command.to_string()))
            .collect();
        records.sort_by_key(|(key, _)| {
            self.default_keys()
                .position(|(default, _)| default == key)
                .unwrap_or(usize::MAX)
        });
        self.table.base = records;
    }

    fn active_as_saved_set(&self) -> SavedSet {
        SavedSet {
            lines: self.changed_lines(),
            table: self.table.clone(),
        }
    }

    /// The lines that a save writes: the keys whose default flag is clear.
    /// INFERRED. The unbinds come first, so that no line evicts a key that a
    /// later line frees.
    fn changed_lines(&self) -> Vec<(String, String)> {
        let table = &self.table;
        let mut lines: Vec<(String, String)> = table
            .modified
            .iter()
            .filter(|key| !table.base.iter().any(|(bound, _)| bound == *key))
            .filter_map(|key| Some((key.clone(), self.stored_command(key)?.to_string())))
            .collect();
        lines.sort();
        let bound = table.base.iter();
        lines.extend(
            bound
                .filter(|(key, _)| table.modified.contains(key))
                .cloned(),
        );
        lines
    }

    /// Give `key` the line of the current saved set, if that set has one.
    pub(crate) fn apply_saved_record(&mut self, key: &str) {
        let saved = &self.saved_set().table;
        if !saved.modified.contains(key) {
            return;
        }
        let command = self.stored_command_in(saved, key).map(str::to_string);
        if let Some(command) = command {
            self.set(key, &command);
            self.table.set_default_flag(key, false);
        }
    }

    /// The saved set that is current: of the character, if it has one, else of the account.
    fn saved_set(&self) -> &SavedSet {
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
        self.character = Some(self.active_as_saved_set());
    }

    pub(crate) fn delete_character(&mut self) {
        self.character = None;
    }
}
