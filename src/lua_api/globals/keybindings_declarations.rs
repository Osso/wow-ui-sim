//! What the loaded binding files declare: commands, rows of the binding list and default keys.

use super::{DEFAULT_KEYS, builtin_body};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::global_strings::get_global_string;
use crate::lua_api::sim_substates::{BindingMetadata, BindingRow, Keybindings};

const OTHER_CATEGORY: &str = "BINDING_HEADER_OTHER";

/// Rows of the actions that can have a `builtin_body`.
const BUILTIN_ROWS: &[(&str, &str)] = &[
    ("TOGGLEACHIEVEMENT", "BINDING_HEADER_INTERFACE"),
    ("TOGGLESIMCOMMANDS", OTHER_CATEGORY),
    ("QUIT", OTHER_CATEGORY),
];

/// Commands that run without a declaration.
const UNDECLARED_KINDS: &[&str] = &["SPELL ", "ITEM ", "MACRO ", "CLICK "];

/// The contexts in the order of their values. VERIFIED: `KeyBindingsDocumentation.lua` of each client.
pub(crate) const CONTEXTS: [&str; 10] = [
    "None",
    "HousingEditor",
    "HousingEditorBasicDecorMode",
    "HousingEditorExpertDecorMode",
    "HousingEditorCustomizeMode",
    "HousingEditorCleanupMode",
    "HousingEditorLayoutMode",
    "HousingEditorBasicAndExpertDecorMode",
    "HousingEditorExteriorCustomizationMode",
    if cfg!(ptr_forever_api) {
        "GamepadModeInGameCore"
    } else {
        "ReservedFutureFeatureBinding01"
    },
];

/// The value of a `bindingContext` text; 0 for an unknown one.
fn context_id(name: &str) -> u8 {
    let found = CONTEXTS.iter().position(|context| *context == name);
    found.unwrap_or(0) as u8
}

/// VERIFIED (clean room answer 656, Q5): an unknown context gives 0 and an unknown type none. The
/// stock files write a tag as the name of a global string; INFERRED: the client stores its text.
pub(crate) fn binding_metadata(binding: &crate::xml::BindingXml) -> BindingMetadata {
    let context = binding.binding_context.as_deref();
    let tags = binding.search_tags.as_deref().unwrap_or_default();
    BindingMetadata {
        context: context.map_or(0, context_id),
        search_tags: tags
            .split([' ', ','])
            .filter(|tag| !tag.is_empty())
            .map(|tag| get_global_string(tag).unwrap_or(tag).to_string())
            .collect(),
        custom_type: (binding.custom_binding_id.as_deref() == Some("VoicePushToTalk")).then_some(0),
    }
}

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

    /// Apply a `default` key of a binding file (VERIFIED, request 185). The default table gets
    /// it only where it has no such key. Then, only if `command` has no active key, the normal
    /// setter assigns the key, which can replace a customized binding, and the saved record of the
    /// key is applied after that. Wrath is UNKNOWN and ignores it.
    pub(crate) fn declare_default(&mut self, key: &str, command: &str) {
        if ACTIVE == ClientProfile::Wrath {
            return;
        }
        let unassigned = self.keys_held_by(command).is_empty();
        let added = self.default_keys().all(|(default, _)| default != key);
        // The setter runs before the default table has the key: it compares the active record.
        if unassigned {
            self.set(key, command);
        }
        if added {
            self.add_declared_default(key, command, unassigned);
        }
        if unassigned {
            self.apply_saved_record(key);
        }
    }

    /// The active key of a new default is at its default. Without one, the default table has the
    /// key and the active bindings must not.
    fn add_declared_default(&mut self, key: &str, command: &str, assigned: bool) {
        let shadowed = self.shadows_default_key(key);
        self.declared_defaults
            .push((key.to_string(), command.to_string()));
        if assigned {
            self.table.modified.remove(key);
        } else if !shadowed {
            self.table.unbound.insert(key.to_string());
        }
    }

    /// The default table: the keys of the simulator, then those of the binding files.
    pub(crate) fn default_keys(&self) -> impl Iterator<Item = (&str, &str)> {
        let simulator = DEFAULT_KEYS
            .iter()
            .map(|entry| (entry.key as &str, entry.action as &str));
        let declared = self
            .declared_defaults
            .iter()
            .map(|(key, action)| (key.as_str(), action.as_str()));
        simulator.chain(declared)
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
            .table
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
            .table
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

    /// Drop what the files of a discarded Lua environment declared.
    pub(crate) fn discard_declarations(&mut self) {
        self.commands.clear();
        self.bodies.clear();
        self.declared_rows.clear();
        self.declared_defaults.clear();
    }
}
