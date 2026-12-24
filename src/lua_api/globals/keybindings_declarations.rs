//! What the loaded binding files declare: commands, rows of the binding list and default keys.

use super::{DEFAULT_KEYS, builtin_body};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::sim_substates::{BindingRow, Keybindings};

const OTHER_CATEGORY: &str = "BINDING_HEADER_OTHER";

/// Rows of the actions that can have a `builtin_body`.
const BUILTIN_ROWS: &[(&str, &str)] = &[
    ("TOGGLEACHIEVEMENT", "BINDING_HEADER_INTERFACE"),
    ("TOGGLESIMCOMMANDS", OTHER_CATEGORY),
    ("QUIT", OTHER_CATEGORY),
];

/// Commands that run without a declaration.
const UNDECLARED_KINDS: &[&str] = &["SPELL ", "ITEM ", "MACRO ", "CLICK "];

impl Keybindings {
    /// `false` when a file already declared `command`: the first declaration wins. Wrath is
    /// UNKNOWN and keeps the later one.
    pub(crate) fn declare_command(&mut self, command: &str) -> bool {
        self.commands.insert(command.to_string()) || ACTIVE == ClientProfile::Wrath
    }

    /// Add the header row and the row of `command`, once.
    pub(crate) fn declare_rows(
        &mut self,
        command: &str,
        header: Option<&str>,
        category: Option<&str>,
    ) {
        if self.declared_rows.iter().any(|row| row.command == command) {
            return;
        }
        let category = category.unwrap_or(OTHER_CATEGORY);
        let header = header.map(|header| format!("HEADER_{header}"));
        for command in header.into_iter().chain([command.to_string()]) {
            self.declared_rows.push(BindingRow {
                command,
                category: category.to_string(),
            });
        }
    }

    /// The rows of the binding list: the declared rows, then the simulator actions.
    pub(crate) fn listed_rows(&self) -> Vec<(&str, &str)> {
        let declared = self
            .declared_rows
            .iter()
            .map(|row| (row.command.as_str(), row.category.as_str()));
        let builtin = BUILTIN_ROWS.iter().copied().filter(|(command, _)| {
            builtin_body(command).is_some() && !self.commands.contains(*command)
        });
        declared.chain(builtin).collect()
    }

    /// Apply a `default` key of a binding file. The default table gets it only where it has no
    /// such key. The active bindings get it only if `command` has no key, also when another
    /// command has the key. A file that loads again after a reload does not change a key of
    /// `decided_keys`. Wrath is UNKNOWN and ignores it.
    pub(crate) fn declare_default(&mut self, key: &str, command: &str) {
        if ACTIVE == ClientProfile::Wrath {
            return;
        }
        let unassigned = self.keys_held_by(command).is_empty();
        let added = self.default_keys().all(|(default, _)| default != key);
        if added {
            self.declared_defaults
                .push((key.to_string(), command.to_string()));
        }
        if unassigned {
            if !self.decided_keys.contains(key) {
                self.set(key, command);
            }
        } else if added && !self.shadows_default_key(key) {
            // The default table has the key now; the active bindings must not.
            self.unbound.insert(key.to_string());
        }
    }

    /// The default table: the keys of the simulator, then those of the binding files.
    fn default_keys(&self) -> impl Iterator<Item = (&str, &str)> {
        let simulator = DEFAULT_KEYS
            .iter()
            .map(|entry| (entry.key as &str, entry.action as &str));
        let declared = self
            .declared_defaults
            .iter()
            .map(|(key, action)| (key.as_str(), action.as_str()));
        simulator.chain(declared)
    }

    /// Whether `key` takes the undeclared `command`: the key is free, has `command`, or has its
    /// default binding. VERIFIED (request 182 part A): the last case is the native default flag.
    /// INFERRED: the flag means an untouched default, here the binding of the default table.
    pub(crate) fn accepts_undeclared(&self, key: &str, command: &str) -> bool {
        let default = self.default_keys().find(|(default, _)| *default == key);
        self.bindings()
            .find(|(bound_key, _)| *bound_key == key)
            .is_none_or(|(_, bound)| bound == command || default.map(|(_, a)| a) == Some(bound))
    }

    /// Default keys that no set binding and no unbind shadows.
    fn unshadowed_defaults(&self) -> impl Iterator<Item = (&str, &str)> {
        self.default_keys()
            .filter(move |(key, _)| !self.shadows_default_key(key))
    }

    /// Every binding without overrides: the default keys, then the set bindings, oldest first.
    /// `GetBindingKey` reports a default key also for an undeclared action. Wrath does not.
    pub(crate) fn bindings(&self) -> impl Iterator<Item = (&str, &str)> {
        let defaults = self
            .unshadowed_defaults()
            .filter(move |(_, action)| ACTIVE != ClientProfile::Wrath || self.has_body(action));
        let set = self
            .base
            .iter()
            .map(|(key, action)| (key.as_str(), action.as_str()));
        defaults.chain(set)
    }

    /// The keys that count against the two keys of `action`, oldest first.
    pub(crate) fn keys_held_by(&self, action: &str) -> Vec<String> {
        let defaults = self
            .unshadowed_defaults()
            .filter(|(_, bound)| *bound == action)
            .map(|(key, _)| key);
        let set = self
            .base
            .iter()
            .filter(|(_, bound)| bound == action)
            .map(|(key, _)| key.as_str());
        defaults.chain(set).map(str::to_string).collect()
    }

    /// Whether `GetBindingAction` reports `command`: it is declared or needs no declaration.
    /// Wrath reports every bound command.
    pub(crate) fn is_command(&self, command: &str) -> bool {
        ACTIVE == ClientProfile::Wrath
            || self.commands.contains(command)
            || builtin_body(command).is_some()
            || UNDECLARED_KINDS
                .iter()
                .any(|kind| command.starts_with(kind))
    }

    fn has_body(&self, action: &str) -> bool {
        self.bodies.contains_key(action) || builtin_body(action).is_some()
    }

    /// Drop what the files of a discarded Lua environment declared. Set bindings stay.
    pub(crate) fn discard_declarations(&mut self) {
        let bound = self.base.iter().map(|(key, _)| key);
        self.decided_keys = bound.chain(&self.unbound).cloned().collect();
        self.commands.clear();
        self.bodies.clear();
        self.declared_rows.clear();
        self.declared_defaults.clear();
    }
}
