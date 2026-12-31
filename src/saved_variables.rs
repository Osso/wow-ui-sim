//! Saved variables management for addon persistence.
//!
//! WoW addons can declare SavedVariables and SavedVariablesPerCharacter in
//! their `.toc` files. These are global Lua tables that persist between
//! sessions.
//!
//! Storage uses WoW-compatible Lua format (`VarName = { ... }`), so files can
//! be shared between the simulator and a real WoW installation.
//!
//! Explicit session directories restore their saved scopes before falling back
//! to read-only WTF imports. Ordinary simulator storage retains import priority.

#[cfg(test)]
#[path = "saved_variables_details_tests.rs"]
mod saved_variables_details_tests;
#[cfg(test)]
#[path = "saved_variables_load_tests.rs"]
mod saved_variables_load_tests;
#[cfg(test)]
#[path = "saved_variables_model_tests.rs"]
mod saved_variables_model_tests;
#[path = "saved_variables_parse.rs"]
mod saved_variables_parse;
#[path = "saved_variables_serialize.rs"]
mod saved_variables_serialize;
#[path = "saved_variables_table_size_cache.rs"]
mod saved_variables_table_size_cache;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::lua_api::methods::{
    borrow_state_mut, call_function_state, create_table, registry_table_or_create, table_get,
    table_set,
};
use rilua::LuaApiMut;
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::string::LuaString;

use crate::edit_mode_store::{EditModeCopyPaths, EditModeStorage};
use sim_edit_mode::{AbsentCaches, CacheText, ImportProblems, LayoutSnapshot};

use saved_variables_parse::parse_saved_variables_file_with_cache;
use saved_variables_serialize::serialize_assignment;
use saved_variables_table_size_cache::{load_table_size_cache, save_table_sizes_or_warn};

const DEFAULT_MAX_SAVED_VARIABLE_BYTES: u64 = 2 * 1024 * 1024;

/// Read-only source for importing WTF saved variables from a real WoW installation.
///
/// Writes always go to `SavedVariablesManager::storage_dir`, never back to this
/// path.
#[derive(Debug, Clone)]
pub struct WtfConfig {
    pub wtf_path: PathBuf,
    pub account: String,
    pub realm: String,
    pub character: String,
}

impl WtfConfig {
    pub fn new(wtf_path: impl Into<PathBuf>, account: &str, realm: &str, character: &str) -> Self {
        Self {
            wtf_path: wtf_path.into(),
            account: account.to_string(),
            realm: realm.to_string(),
            character: character.to_string(),
        }
    }

    pub fn account_saved_vars_path(&self) -> PathBuf {
        self.wtf_path
            .join("Account")
            .join(&self.account)
            .join("SavedVariables")
    }

    pub fn character_saved_vars_path(&self) -> PathBuf {
        self.wtf_path
            .join("Account")
            .join(&self.account)
            .join(&self.realm)
            .join(&self.character)
            .join("SavedVariables")
    }

    pub fn account_saved_vars_file(&self, addon_name: &str) -> PathBuf {
        self.account_saved_vars_path()
            .join(format!("{}.lua", addon_name))
    }

    pub fn account_bindings_cache_file(&self) -> PathBuf {
        self.wtf_path
            .join("Account")
            .join(&self.account)
            .join("bindings-cache.wtf")
    }

    pub fn character_click_bindings_cache_file(&self) -> PathBuf {
        self.wtf_path
            .join("Account")
            .join(&self.account)
            .join(&self.realm)
            .join(&self.character)
            .join("click-bindings-cache.txt")
    }

    pub fn character_saved_vars_file(&self, addon_name: &str) -> PathBuf {
        self.character_saved_vars_path()
            .join(format!("{}.lua", addon_name))
    }

    pub fn edit_mode_account_cache_file(&self) -> PathBuf {
        self.wtf_path
            .join("Account")
            .join(&self.account)
            .join("edit-mode-cache-account.txt")
    }

    pub fn edit_mode_character_cache_file(&self) -> PathBuf {
        self.wtf_path
            .join("Account")
            .join(&self.account)
            .join(&self.realm)
            .join(&self.character)
            .join("edit-mode-cache-character.txt")
    }
}

/// Registry table: addon name to its loaded values that addon code can clobber.
const LOADED_VALUES_REGISTRY_KEY: &str = "__saved_variables_loaded_values";

/// Result of resolving one addon's account or character input in this VM.
#[derive(Debug, Clone)]
enum LoadResult {
    Loaded,
    MissingImport,
    Failed(LoadFailure),
}

#[derive(Debug, Clone)]
struct LoadFailure {
    message: String,
    path: PathBuf,
    wtf_input: bool,
    reload: bool,
    retry_in_fresh_environment: bool,
}

/// Manages saved variables for all loaded addons.
#[derive(Debug)]
pub struct SavedVariablesManager {
    storage_dir: PathBuf,
    character_name: String,
    realm_name: String,
    registered: HashMap<String, Vec<String>>,
    registered_per_char: HashMap<String, Vec<String>>,
    wtf_config: Option<WtfConfig>,
    reload_saved_addons: std::collections::HashSet<String>,
    max_load_bytes: Option<u64>,
    load_results: HashMap<(String, bool), LoadResult>,
    prefer_session_storage: bool,
    edit_mode_storage: EditModeStorage,
    edit_mode_snapshot: Option<LayoutSnapshot>,
}

/// Resolve simulator SavedVariables storage, preserving the legacy environment override.
pub fn saved_variables_storage_dir(session_wtf_path: &std::path::Path, explicit: bool) -> PathBuf {
    if !explicit
        && let Some(path) = std::env::var_os("WOW_SIM_STORAGE_DIR").filter(|path| !path.is_empty())
    {
        return PathBuf::from(path);
    }
    session_wtf_path.join("SavedVariables")
}

impl SavedVariablesManager {
    pub fn new() -> Self {
        Self::with_storage_dir(saved_variables_storage_dir(
            &crate::paths::default_session_wtf_path(),
            false,
        ))
    }

    pub fn with_storage_dir(storage_dir: PathBuf) -> Self {
        Self {
            storage_dir,
            character_name: "SimPlayer".to_string(),
            realm_name: crate::lua_api::state_types::DEFAULT_REALM_NAME.to_string(),
            registered: HashMap::new(),
            registered_per_char: HashMap::new(),
            wtf_config: None,
            reload_saved_addons: std::collections::HashSet::new(),
            max_load_bytes: max_load_bytes_from_env(),
            load_results: HashMap::new(),
            prefer_session_storage: false,
            edit_mode_storage: EditModeStorage::Off,
            edit_mode_snapshot: None,
        }
    }

    /// Reuse saved state from an explicit session, importing only missing scopes.
    pub fn with_session_wtf_path(session: &Path) -> Self {
        Self {
            prefer_session_storage: true,
            ..Self::with_storage_dir(session.join("SavedVariables"))
        }
    }

    /// Restore a simulator-owned model using the SavedVariables data parser only.
    pub(crate) fn load_model(&self, state: &mut LuaState, name: &str) -> crate::Result<Val> {
        let path = self.storage_path(name, false);
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                verify_missing_file(&path)?;
                return Ok(Val::Nil);
            }
            Err(error) => {
                return Err(crate::Error::Other(format!(
                    "read model {}: {error}",
                    path.display()
                )));
            }
        };
        saved_variables_parse::parse_model_value(state, &content).map_err(|error| {
            crate::Error::Other(format!("parse model {}: {error}", path.display()))
        })
    }

    /// Persist a private model table in the existing SavedVariables format/directory.
    pub(crate) fn save_model(
        &self,
        state: &mut LuaState,
        name: &str,
        value: Val,
    ) -> crate::Result<()> {
        let path = self.storage_path(name, false);
        let mut output = String::new();
        serialize_assignment(&mut output, state, "preferences", value)?;
        crate::fs_atomic::write_atomic(&path, output.as_bytes()).map_err(|error| {
            crate::Error::Other(format!("write model {}: {error}", path.display()))
        })
    }

    /// A manager with the same inputs and storage, for addons that load during the game.
    /// Its owner adds their declarations with `absorb` before it saves.
    pub(crate) fn for_on_demand_addons(&self) -> Self {
        Self {
            storage_dir: self.storage_dir.clone(),
            character_name: self.character_name.clone(),
            realm_name: self.realm_name.clone(),
            registered: HashMap::new(),
            registered_per_char: HashMap::new(),
            wtf_config: self.wtf_config.clone(),
            reload_saved_addons: self.reload_saved_addons.clone(),
            max_load_bytes: self.max_load_bytes,
            load_results: self.load_results.clone(),
            prefer_session_storage: self.prefer_session_storage,
            edit_mode_storage: EditModeStorage::Off,
            edit_mode_snapshot: None,
        }
    }

    /// Take the declarations of `loaded` and the results of their inputs.
    pub(crate) fn absorb(&mut self, loaded: Self) {
        for ((addon, per_character), result) in loaded.load_results {
            let declarations = if per_character {
                &loaded.registered_per_char
            } else {
                &loaded.registered
            };
            if declarations.contains_key(&addon) {
                self.load_results.insert((addon, per_character), result);
            }
        }
        self.registered.extend(loaded.registered);
        self.registered_per_char.extend(loaded.registered_per_char);
    }

    /// Forget VM handles and declarations; the fresh addon graph registers them again.
    #[cfg(test)]
    pub(crate) fn retire_lua_environment(&mut self) {
        self.retire_lua_environment_excluding(|_| false);
    }

    /// Keep reload storage only for declarations actually saved by the retiring VM.
    pub(crate) fn retire_lua_environment_excluding(&mut self, excluded: impl Fn(&str) -> bool) {
        self.reload_saved_addons.extend(
            self.registered
                .keys()
                .chain(self.registered_per_char.keys())
                .filter(|addon| !excluded(addon))
                .cloned(),
        );
        self.discard_lua_environment();
    }

    /// Discard a partial VM without claiming that its declarations were saved.
    pub(crate) fn discard_lua_environment(&mut self) {
        let registered = &self.registered;
        let registered_per_char = &self.registered_per_char;
        self.load_results.retain(|(addon, per_character), result| {
            let declarations = if *per_character {
                registered_per_char.get(addon)
            } else {
                registered.get(addon)
            };
            if declarations.is_some_and(|names| !names.is_empty())
                && let LoadResult::Failed(failure) = result
            {
                failure.retry_in_fresh_environment = true;
                true
            } else {
                false
            }
        });
        self.registered.clear();
        self.registered_per_char.clear();
    }

    #[cfg(feature = "client-wrath")]
    pub(crate) fn character_storage_dir(&self) -> PathBuf {
        self.storage_dir
            .join(&self.realm_name)
            .join(&self.character_name)
    }

    pub fn set_character(&mut self, name: &str, realm: &str) {
        self.character_name = name.to_string();
        self.realm_name = realm.to_string();
    }

    pub fn set_wtf_config(&mut self, config: WtfConfig) {
        self.character_name = config.character.clone();
        self.realm_name = config.realm.clone();
        self.wtf_config = Some(config);
    }

    pub fn wtf_config(&self) -> Option<&WtfConfig> {
        self.wtf_config.as_ref()
    }

    pub fn set_max_load_bytes(&mut self, max_load_bytes: Option<u64>) {
        self.max_load_bytes = max_load_bytes;
    }

    /// Load configured WTF scopes, restoring explicit session scopes first.
    ///
    /// Returns the number of files loaded (0, 1, or 2 for account + character).
    pub fn load_wtf_for_addon(
        &mut self,
        state: &mut LuaState,
        addon_name: &str,
    ) -> crate::Result<usize> {
        if self.reload_saved_addons.contains(addon_name) {
            return Ok(0);
        }
        let Some(config) = self.wtf_config.clone() else {
            return Ok(0);
        };
        let mut loaded = 0;
        let mut failures = Vec::new();
        for (per_character, path) in [
            (false, config.account_saved_vars_file(addon_name)),
            (true, config.character_saved_vars_file(addon_name)),
        ] {
            match self
                .load_results
                .get(&(addon_name.to_owned(), per_character))
            {
                Some(LoadResult::Failed(error)) if error.retry_in_fresh_environment => {
                    let failure = error.clone();
                    match self.retry_failed_scope(state, addon_name, per_character, failure) {
                        Ok(()) => loaded += 1,
                        Err(error) => failures.push(error.to_string()),
                    }
                    continue;
                }
                Some(LoadResult::Failed(error)) => {
                    failures.push(error.message.clone());
                    continue;
                }
                Some(_) => continue,
                None => {}
            }
            match self.load_import_scope(state, addon_name, per_character, &path) {
                Ok(true) => loaded += 1,
                Ok(false) => {}
                Err(error) => failures.push(error.to_string()),
            }
        }
        if failures.is_empty() {
            Ok(loaded)
        } else {
            Err(crate::Error::Other(failures.join("; ")))
        }
    }

    /// Use the simulator copies of the Edit Mode state in this session.
    pub fn set_edit_mode_storage(&mut self, storage: EditModeStorage) {
        self.edit_mode_storage = storage;
    }

    /// Keep the layouts of a ServerSnapshot capture for each world entry of this process.
    pub(crate) fn set_edit_mode_snapshot(&mut self, snapshot: LayoutSnapshot) {
        self.edit_mode_snapshot = Some(snapshot);
    }

    /// Load the EditMode layout caches host-side (no native Lua loader;
    /// see `c_edit_mode_cache::load_caches`), then the ServerSnapshot capture, then
    /// the simulator copies.
    /// Returns whether a WTF file was imported and none had a problem. A problem
    /// is reported and stops only the saving of its part.
    pub fn load_edit_mode_cache(&self, state: &mut LuaState) -> crate::Result<bool> {
        if self.wtf_config.is_none() && self.edit_mode_storage == EditModeStorage::Off {
            return Ok(false);
        }
        // A new world entry in the same process ends the previous session.
        let rule_14 = crate::c_api::c_edit_mode_cache::game_rule_14_active(state);
        borrow_state_mut(state)?.save_edit_mode_changes(rule_14);
        let account = self.read_wtf_file(WtfConfig::edit_mode_account_cache_file);
        let character = self.read_wtf_file(WtfConfig::edit_mode_character_cache_file);
        let imported = matches!(account, Ok(Some(_))) || matches!(character, Ok(Some(_)));
        // VERIFIED (Q3/EM2): initialize the preset count even when both
        // files are absent, so SetActiveLayout(4) works without caches.
        let problems = crate::c_api::c_edit_mode_cache::load_caches(
            state,
            cache_text(&account),
            cache_text(&character),
        );
        let complete = problems == ImportProblems::default();
        let absent = AbsentCaches {
            account: matches!(account, Ok(None)),
            character: matches!(character, Ok(None)),
        };
        self.apply_edit_mode_snapshot(state, absent)?;
        borrow_state_mut(state)?.open_edit_mode_store(
            self.edit_mode_storage,
            self.edit_mode_copy_paths(),
            problems,
        );
        Ok(imported && complete)
    }

    fn apply_edit_mode_snapshot(
        &self,
        state: &mut LuaState,
        absent: AbsentCaches,
    ) -> crate::Result<()> {
        let Some(snapshot) = &self.edit_mode_snapshot else {
            return Ok(());
        };
        if !crate::c_api::c_edit_mode_cache::apply_snapshot(state, snapshot, absent)? {
            crate::logging::eprintln_elapsed(&format!(
                "[ServerSnapshot] the active Edit Mode layout {:?} is not in the list",
                snapshot.active_name().unwrap_or_default()
            ));
        }
        Ok(())
    }

    /// The text of one WTF file, `None` without it, or the read error.
    fn read_wtf_file(&self, path: fn(&WtfConfig) -> PathBuf) -> Result<Option<String>, String> {
        let Some(config) = &self.wtf_config else {
            return Ok(None);
        };
        match fs::read_to_string(path(config)) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    fn edit_mode_copy_paths(&self) -> EditModeCopyPaths {
        let account = self
            .wtf_config
            .as_ref()
            .map_or("SimAccount", |config| config.account.as_str());
        let directory = self
            .storage_dir
            .join("EditMode")
            .join(crate::client_profile::ACTIVE.cache_subdir())
            .join(account);
        EditModeCopyPaths {
            account: directory.join("account.json"),
            character: directory
                .join(&self.realm_name)
                .join(format!("{}.json", self.character_name)),
        }
    }

    /// Initialize saved variables for an addon before it loads.
    pub fn init_for_addon(
        &mut self,
        state: &mut LuaState,
        addon_name: &str,
        saved_vars: &[String],
        saved_vars_per_char: &[String],
    ) -> crate::Result<()> {
        let result = self.load_declared_scopes(state, addon_name, saved_vars, saved_vars_per_char);
        remember_loaded_values(
            state,
            addon_name,
            saved_vars.iter().chain(saved_vars_per_char),
        );
        result
    }

    /// Wrath executes each declared scope once after addon code, overwriting defaults.
    pub(crate) fn load_after_addon_code(
        &mut self,
        state: &mut LuaState,
        addon_name: &str,
        saved_vars: &[String],
        saved_vars_per_char: &[String],
    ) -> crate::Result<()> {
        self.load_declared_scopes(state, addon_name, saved_vars, saved_vars_per_char)
    }

    fn load_declared_scopes(
        &mut self,
        state: &mut LuaState,
        addon_name: &str,
        saved_vars: &[String],
        saved_vars_per_char: &[String],
    ) -> crate::Result<()> {
        self.remember_registered_vars(addon_name, saved_vars, saved_vars_per_char);
        let mut failures = Vec::new();
        for (per_character, names) in [(false, saved_vars), (true, saved_vars_per_char)] {
            if !names.is_empty()
                && let Err(error) = self.load_registered_scope(state, addon_name, per_character)
            {
                failures.push(error.to_string());
            }
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(crate::Error::Other(failures.join("; ")))
        }
    }

    /// Restore saved-variable globals that addon top-level code clobbered with
    /// an empty table after the persisted value had already loaded.
    pub fn restore_clobbered_globals(state: &mut LuaState, addon_name: &str) -> usize {
        let addons = registry_table_or_create(state, LOADED_VALUES_REGISTRY_KEY);
        let Val::Table(values) = table_get(state, addons, addon_name) else {
            return 0;
        };
        table_set(state, addons, addon_name, Val::Nil);
        let entries = state
            .gc
            .tables
            .get(values)
            .map_or_else(Vec::new, |values| values.hash_entries());

        let mut restored = 0;
        for (name, loaded_value) in entries {
            let Val::Str(name) = name else { continue };
            if table_is_empty(state, global_value(state, name)) {
                set_global_value(state, name, loaded_value);
                restored += 1;
            }
        }
        restored
    }

    /// Seed declared SavedVariables globals with empty tables without touching
    /// on-disk storage. This keeps addon startup behavior deterministic even
    /// when persistence is disabled via `--no-saved-vars`.
    pub fn seed_declared_globals(
        state: &mut LuaState,
        saved_vars: &[String],
        saved_vars_per_char: &[String],
    ) {
        seed_missing_globals(state, saved_vars);
        seed_missing_globals(state, saved_vars_per_char);
    }

    /// Save the readable scopes of an addon in WoW-compatible Lua format.
    /// Returns whether a file was written.
    pub fn save_addon(&self, state: &mut LuaState, addon_name: &str) -> crate::Result<bool> {
        let account = self.write_registered_file(state, addon_name, false);
        let character = self.write_registered_file(state, addon_name, true);
        Ok(account? | character?)
    }

    /// Save the readable scopes of all addons.
    pub fn save_all(&self, state: &mut LuaState) -> crate::Result<()> {
        self.save_all_excluding(state, |_| false).map(|_| ())
    }

    /// Save the readable scopes of all addons that are not excluded.
    /// Returns the addons with a written file, or an error that names each addon with a
    /// failed write. A failed write does not stop the other addons.
    pub(crate) fn save_all_excluding(
        &self,
        state: &mut LuaState,
        excluded: impl Fn(&str) -> bool,
    ) -> crate::Result<Vec<String>> {
        let mut saved = Vec::new();
        let mut failures = Vec::new();
        for addon in self.registered_addons() {
            if excluded(addon) {
                continue;
            }
            match self.save_addon(state, addon) {
                Ok(true) => saved.push(addon.clone()),
                Ok(false) => {}
                Err(error) => failures.push(format!("{addon}: {error}")),
            }
        }
        if failures.is_empty() {
            Ok(saved)
        } else {
            Err(crate::Error::Other(format!(
                "SavedVariables not written: {}",
                failures.join("; ")
            )))
        }
    }

    /// Addon and description of each declared scope whose input failed in this VM.
    /// These scopes are never written.
    pub(crate) fn failed_inputs(&self) -> Vec<(String, String)> {
        let mut failed = Vec::new();
        for addon in self.registered_addons() {
            for (per_character, scope) in [(false, "account"), (true, "character")] {
                if let Some(failure) = self.failed_scope(addon, per_character) {
                    let path = failure.path.display();
                    let message = &failure.message;
                    failed.push((
                        addon.clone(),
                        format!("{addon} {scope} SavedVariables {path}: {message}"),
                    ));
                }
            }
        }
        failed
    }

    fn failed_scope(&self, addon: &str, per_character: bool) -> Option<&LoadFailure> {
        if !self.has_registered_scope(addon, per_character) {
            return None;
        }
        match self.load_results.get(&(addon.to_owned(), per_character)) {
            Some(LoadResult::Failed(failure)) => Some(failure),
            _ => None,
        }
    }

    fn retry_failed_scope(
        &mut self,
        state: &mut LuaState,
        addon: &str,
        per_character: bool,
        mut failure: LoadFailure,
    ) -> crate::Result<()> {
        match self.load_scope_file(
            state,
            addon,
            per_character,
            &failure.path,
            failure.wtf_input,
            failure.reload,
        )? {
            true => Ok(()),
            false => {
                failure.message = format!(
                    "Previously failed SavedVariables input is missing: {}",
                    failure.path.display()
                );
                failure.retry_in_fresh_environment = false;
                log_input_failure(addon, &failure.message);
                let error = crate::Error::Other(failure.message.clone());
                self.load_results.insert(
                    (addon.to_owned(), per_character),
                    LoadResult::Failed(failure),
                );
                Err(error)
            }
        }
    }

    fn has_registered_scope(&self, addon: &str, per_character: bool) -> bool {
        self.registered_vars_for(addon, per_character)
            .is_some_and(|variables| !variables.is_empty())
    }

    pub fn registered_addons(&self) -> Vec<&String> {
        self.registered
            .keys()
            .chain(self.registered_per_char.keys())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    fn remember_registered_vars(
        &mut self,
        addon_name: &str,
        saved_vars: &[String],
        saved_vars_per_char: &[String],
    ) {
        if !saved_vars.is_empty() {
            self.registered
                .insert(addon_name.to_string(), saved_vars.to_vec());
        }
        if !saved_vars_per_char.is_empty() {
            self.registered_per_char
                .insert(addon_name.to_string(), saved_vars_per_char.to_vec());
        }
    }

    fn load_registered_scope(
        &mut self,
        state: &mut LuaState,
        addon_name: &str,
        per_character: bool,
    ) -> crate::Result<()> {
        match self
            .load_results
            .get(&(addon_name.to_owned(), per_character))
        {
            Some(LoadResult::Loaded) => return Ok(()),
            Some(LoadResult::Failed(error)) if error.retry_in_fresh_environment => {
                let failure = error.clone();
                return self.retry_failed_scope(state, addon_name, per_character, failure);
            }
            Some(LoadResult::Failed(error)) => {
                return Err(crate::Error::Other(error.message.clone()));
            }
            Some(LoadResult::MissingImport) | None => {}
        }
        let reload = self.reload_saved_addons.contains(addon_name);
        let local_path = self.storage_path(addon_name, per_character);
        if reload {
            return self
                .load_scope_file(state, addon_name, per_character, &local_path, false, true)
                .map(|_| ());
        }
        if let Some(config) = self.wtf_config.as_ref()
            && !self
                .load_results
                .contains_key(&(addon_name.to_owned(), per_character))
        {
            let path = if per_character {
                config.character_saved_vars_file(addon_name)
            } else {
                config.account_saved_vars_file(addon_name)
            };
            if self.load_import_scope(state, addon_name, per_character, &path)? {
                return Ok(());
            }
        }
        self.load_scope_file(state, addon_name, per_character, &local_path, false, false)
            .map(|_| ())
    }

    fn load_import_scope(
        &mut self,
        state: &mut LuaState,
        addon_name: &str,
        per_character: bool,
        import: &Path,
    ) -> crate::Result<bool> {
        if self.prefer_session_storage {
            let local = self.storage_path(addon_name, per_character);
            if self.load_scope_file(state, addon_name, per_character, &local, false, false)? {
                return Ok(true);
            }
        }
        self.load_scope_file(state, addon_name, per_character, import, true, false)
    }

    fn load_scope_file(
        &mut self,
        state: &mut LuaState,
        addon_name: &str,
        per_character: bool,
        path: &Path,
        wtf_input: bool,
        reload: bool,
    ) -> crate::Result<bool> {
        let loaded = (|| -> crate::Result<bool> {
            let metadata = match fs::symlink_metadata(path) {
                Ok(metadata) if metadata.file_type().is_symlink() => {
                    // A dangling link is failed input, not an absent file.
                    Ok(fs::metadata(path).map_err(|error| {
                        crate::Error::Other(format!(
                            "Resolve SavedVariables link {}: {error}",
                            path.display()
                        ))
                    })?)
                }
                result => result,
            };
            match metadata {
                Ok(metadata) if !metadata.file_type().is_file() => {
                    return Err(crate::Error::Other(format!(
                        "SavedVariables input is not a regular file: {}",
                        path.display()
                    )));
                }
                Ok(metadata)
                    if !reload
                        && self
                            .max_load_bytes
                            .is_some_and(|limit| metadata.len() > limit) =>
                {
                    return Err(crate::Error::Other(format!(
                        "SavedVariables input exceeds the configured byte limit: {}",
                        path.display()
                    )));
                }
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound && !reload => {
                    verify_missing_file(path)?;
                    return Ok(false);
                }
                Err(error) => {
                    return Err(crate::Error::Other(format!(
                        "Read SavedVariables {}: {error}",
                        path.display()
                    )));
                }
            }
            let content = fs::read(path).map_err(|error| {
                crate::Error::Other(format!("Read SavedVariables {}: {error}", path.display()))
            })?;
            if !reload
                && self
                    .max_load_bytes
                    .is_some_and(|limit| content.len() as u64 > limit)
            {
                return Err(crate::Error::Other(format!(
                    "SavedVariables input exceeds the configured byte limit: {}",
                    path.display()
                )));
            }
            self.execute_lua_bytes(
                state,
                path,
                if wtf_input { "@WTF" } else { "@SavedVariables" },
                &content,
            )?;
            Ok(true)
        })();
        let result = match &loaded {
            Ok(false) if wtf_input => LoadResult::MissingImport,
            Ok(_) => LoadResult::Loaded,
            Err(error) => LoadResult::Failed(LoadFailure {
                message: error.to_string(),
                path: path.to_path_buf(),
                wtf_input,
                reload,
                retry_in_fresh_environment: false,
            }),
        };
        if let LoadResult::Failed(failure) = &result {
            log_input_failure(addon_name, &failure.message);
        }
        self.load_results
            .insert((addon_name.to_owned(), per_character), result);
        if wtf_input && matches!(loaded, Ok(true)) {
            crate::lua_api::workarounds::sanitize_imported_wtf_addon_saved_variables(
                state, addon_name,
            );
        }
        loaded
    }

    fn execute_lua_bytes(
        &self,
        state: &mut LuaState,
        path: &Path,
        chunk_prefix: &str,
        content: &[u8],
    ) -> crate::Result<()> {
        let content = content.strip_prefix(b"\xef\xbb\xbf").unwrap_or(content);
        let mut table_size_cache = load_table_size_cache(&self.storage_dir, path);
        // Parse literal data directly when possible; other Lua syntax uses the VM.
        if let Ok(source) = std::str::from_utf8(content)
            && parse_saved_variables_file_with_cache(state, source, Some(&mut table_size_cache))
                .is_ok()
        {
            save_table_sizes_or_warn(&self.storage_dir, path, &table_size_cache);
            return Ok(());
        }

        let chunk_name = format!(
            "{}/{}",
            chunk_prefix,
            path.file_name().unwrap_or_default().to_string_lossy()
        );
        let func = LuaApiMut::load_bytes(state, content, &chunk_name)?;
        call_function_state(state, Val::Function(func.gc_ref()), &[])?;
        Ok(())
    }

    fn write_registered_file(
        &self,
        state: &mut LuaState,
        addon_name: &str,
        per_character: bool,
    ) -> crate::Result<bool> {
        let Some(variable_names) = self.registered_vars_for(addon_name, per_character) else {
            return Ok(false);
        };
        if variable_names.is_empty() || self.failed_scope(addon_name, per_character).is_some() {
            return Ok(false);
        }
        let path = self.storage_path(addon_name, per_character);
        self.write_vars_file(state, variable_names, &path)?;
        Ok(true)
    }

    fn write_vars_file(
        &self,
        state: &mut LuaState,
        vars: &[String],
        path: &Path,
    ) -> crate::Result<()> {
        let mut output = String::from("\n");

        for var_name in vars {
            let value = get_global(state, var_name);
            serialize_assignment(&mut output, state, var_name, value)?;
        }

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| crate::Error::Other(e.to_string()))?;
        }
        crate::fs_atomic::write_atomic(path, output.as_bytes())
            .map_err(|e| crate::Error::Other(e.to_string()))?;
        Ok(())
    }

    fn registered_vars_for(&self, addon_name: &str, per_character: bool) -> Option<&[String]> {
        if per_character {
            return self.registered_per_char.get(addon_name).map(Vec::as_slice);
        }
        self.registered.get(addon_name).map(Vec::as_slice)
    }

    fn storage_path(&self, addon_name: &str, per_character: bool) -> PathBuf {
        if per_character {
            return self
                .storage_dir
                .join(&self.realm_name)
                .join(&self.character_name)
                .join(format!("{}.lua", addon_name));
        }
        self.storage_dir.join(format!("{}.lua", addon_name))
    }
}

impl Default for SavedVariablesManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Some platforms report a non-directory path ancestor as `NotFound`. That is
/// an unreadable input, not verified absence eligible for initializing new data.
fn verify_missing_file(path: &Path) -> crate::Result<()> {
    for ancestor in path.ancestors().skip(1) {
        let ancestor = if ancestor.as_os_str().is_empty() {
            Path::new(".")
        } else {
            ancestor
        };
        match fs::metadata(ancestor) {
            Ok(metadata) if metadata.is_dir() => return Ok(()),
            Ok(_) => {
                return Err(crate::Error::Other(format!(
                    "SavedVariables ancestor is not a directory: {}",
                    ancestor.display()
                )));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(crate::Error::Other(format!(
                    "Inspect SavedVariables ancestor {}: {error}",
                    ancestor.display()
                )));
            }
        }
    }
    Err(crate::Error::Other(format!(
        "Could not verify SavedVariables absence: {}",
        path.display()
    )))
}

fn cache_text(file: &Result<Option<String>, String>) -> CacheText<'_> {
    match file {
        Ok(text) => Ok(text.as_deref()),
        Err(error) => Err(error.clone()),
    }
}

/// Keep the loaded values that `restore_clobbered_globals` can restore. The registry holds
/// them, because addon code can run a collection after it replaced the global.
fn remember_loaded_values<'a>(
    state: &mut LuaState,
    addon_name: &str,
    names: impl Iterator<Item = &'a String>,
) {
    let mut restorable = Vec::new();
    for name in names {
        let value = get_global(state, name);
        if can_restore_clobbered_value(state, value) {
            restorable.push((name, value));
        }
    }
    if restorable.is_empty() {
        return;
    }
    let addons = registry_table_or_create(state, LOADED_VALUES_REGISTRY_KEY);
    let values = create_table(state);
    table_set(state, addons, addon_name, values);
    for (name, value) in restorable {
        table_set(state, values, name, value);
    }
}

fn get_global(state: &mut LuaState, name: &str) -> Val {
    let key = state.gc.intern_string(name.as_bytes());
    global_value(state, key)
}

fn global_value(state: &LuaState, key: GcRef<LuaString>) -> Val {
    state
        .gc
        .tables
        .get(state.global)
        .map(|globals| globals.get_str(key, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

fn log_input_failure(addon: &str, message: &str) {
    crate::logging::eprintln_elapsed(&format!(
        "Warning: Failed to load SavedVariables for {addon}: {message}"
    ));
}

fn set_global(state: &mut LuaState, name: &str, value: Val) {
    let key = state.gc.intern_string(name.as_bytes());
    set_global_value(state, key, value);
}

fn set_global_value(state: &mut LuaState, key: GcRef<LuaString>, value: Val) {
    if let Some(globals) = state.gc.tables.get_mut(state.global) {
        let _ = globals.raw_set(Val::Str(key), value, &state.gc.string_arena);
    }
    // An addon that loads during the game writes while a collection can be in progress.
    state.gc.barrier_back(state.global);
}

fn table_has_entries(state: &LuaState, value: Val) -> bool {
    let Val::Table(table_ref) = value else {
        return false;
    };
    let Some(table) = state.gc.tables.get(table_ref) else {
        return false;
    };

    table.array_slice().iter().any(|value| !value.is_nil()) || !table.hash_entries().is_empty()
}

fn can_restore_clobbered_value(state: &LuaState, loaded_value: Val) -> bool {
    // GTFO-style saved variables carry a schema marker and are sometimes
    // reset to `{}` by top-level addon code before VARIABLES_LOADED.
    // Require the marker so huge addon-managed caches are not rehydrated
    // after an intentional empty-table reset.
    table_has_string_key(state, loaded_value, b"DataCode")
}

fn table_has_string_key(state: &LuaState, value: Val, key: &[u8]) -> bool {
    let Val::Table(table_ref) = value else {
        return false;
    };
    let Some(table) = state.gc.tables.get(table_ref) else {
        return false;
    };

    table.hash_entries().iter().any(|(entry_key, _)| {
        let Val::Str(string_ref) = entry_key else {
            return false;
        };
        state
            .gc
            .string_arena
            .get(*string_ref)
            .is_some_and(|string| string.data() == key)
    })
}

fn table_is_empty(state: &LuaState, value: Val) -> bool {
    matches!(value, Val::Table(_)) && !table_has_entries(state, value)
}

fn seed_missing_globals(state: &mut LuaState, variable_names: &[String]) {
    for variable_name in variable_names {
        let already_present = !matches!(get_global(state, variable_name), Val::Nil);
        if already_present {
            continue;
        }
        let empty_table = create_table(state);
        set_global(state, variable_name, empty_table);
    }
}

fn max_load_bytes_from_env() -> Option<u64> {
    match std::env::var("WOW_SIM_MAX_SAVED_VARIABLE_BYTES") {
        Ok(value) if value == "0" => None,
        Ok(value) => value.parse().ok(),
        Err(_) => Some(DEFAULT_MAX_SAVED_VARIABLE_BYTES),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::lua_api::WowLuaEnv;
    use crate::lua_api::methods::table_get_static;
    use rilua::LuaApiMut;
    use rilua::Val;

    use super::{SavedVariablesManager, WtfConfig, get_global};

    #[test]
    fn oversized_local_saved_variables_fail_instead_of_counting_as_loaded() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(
            dir.path().join("HugeAddon.lua"),
            "\nHugeDB = { value = 'should not load' }\n",
        )
        .expect("write saved variables");

        let env = WowLuaEnv::new().expect("env");
        let mut mgr = SavedVariablesManager::with_storage_dir(dir.path().to_path_buf());
        mgr.set_max_load_bytes(Some(8));

        {
            let mut lua = env.rilua_mut();
            let error = mgr
                .init_for_addon(lua.state_mut(), "HugeAddon", &["HugeDB".to_string()], &[])
                .expect_err("oversized input is a load failure");
            assert!(error.to_string().contains("byte limit"));
        }

        let value_type: String = env.eval("return type(HugeDB)").expect("probe should run");
        assert_eq!(value_type, "nil");
    }

    #[test]
    fn wtf_saved_variables_win_over_simulator_storage() {
        let local_dir = tempfile::tempdir().expect("local tempdir");
        let wtf_dir = tempfile::tempdir().expect("wtf tempdir");
        let wtf_account_dir = wtf_dir.path().join("Account/TestAccount/SavedVariables");
        fs::create_dir_all(&wtf_account_dir).expect("create wtf saved variables dir");
        fs::write(
            wtf_account_dir.join("BlizzMove.lua"),
            "\nBlizzMoveDB = { source = 'wtf' }\n",
        )
        .expect("write wtf saved variables");
        fs::write(
            local_dir.path().join("BlizzMove.lua"),
            "\nBlizzMoveDB = { source = 'local' }\n",
        )
        .expect("write local saved variables");

        let env = WowLuaEnv::new().expect("env");
        let mut mgr = SavedVariablesManager::with_storage_dir(local_dir.path().to_path_buf());
        mgr.set_wtf_config(WtfConfig::new(
            wtf_dir.path(),
            "TestAccount",
            "TestRealm",
            "TestCharacter",
        ));
        let saved_vars = ["BlizzMoveDB".to_string()];

        {
            let mut lua = env.rilua_mut();
            let loaded = mgr
                .load_wtf_for_addon(lua.state_mut(), "BlizzMove")
                .expect("wtf load should succeed");
            assert_eq!(loaded, 1);
            mgr.init_for_addon(lua.state_mut(), "BlizzMove", &saved_vars, &[])
                .expect("saved variable init should not fail");
        }

        let source: String = env
            .eval("return BlizzMoveDB.source")
            .expect("probe should run");
        assert_eq!(source, "wtf");
    }

    #[test]
    fn saved_variables_restore_after_addon_top_level_defaults() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(
            dir.path().join("GTFO.lua"),
            "\nGTFOData = { [\"DataCode\"] = \"4\", [\"source\"] = \"saved\" }\n",
        )
        .expect("write saved variables");

        let env = WowLuaEnv::new().expect("env");
        let mut mgr = SavedVariablesManager::with_storage_dir(dir.path().to_path_buf());
        let saved_vars = ["GTFOData".to_string()];

        {
            let mut lua = env.rilua_mut();
            mgr.init_for_addon(lua.state_mut(), "GTFO", &saved_vars, &[])
                .expect("saved variable init should not fail");
        }

        env.exec("GTFOData = {}")
            .expect("addon top-level defaults should run");

        {
            let mut lua = env.rilua_mut();
            let restored =
                SavedVariablesManager::restore_clobbered_globals(lua.state_mut(), "GTFO");
            assert_eq!(restored, 1);
        }

        let data_code: String = env
            .eval("return GTFOData.DataCode")
            .expect("probe should run");
        let source: String = env
            .eval("return GTFOData.source")
            .expect("probe should run");
        assert_eq!(data_code, "4");
        assert_eq!(source, "saved");
    }

    #[test]
    fn saved_variables_table_size_cache_persists_between_manager_instances() {
        let dir = tempfile::tempdir().expect("tempdir");
        let saved_vars_file = dir.path().join("Large.lua");
        fs::write(
            &saved_vars_file,
            r#"
                TEST_SV = {
                    child = {
                        k1 = true, k2 = true, k3 = true,
                        k4 = true, k5 = true, k6 = true,
                        k7 = true, k8 = true, k9 = true,
                    },
                }
            "#,
        )
        .expect("write saved variables");

        let env = WowLuaEnv::new().expect("env");
        {
            let mut lua = env.rilua_mut();
            let mut manager = SavedVariablesManager::with_storage_dir(dir.path().to_path_buf());
            manager
                .init_for_addon(lua.state_mut(), "Large", &["TEST_SV".to_string()], &[])
                .expect("initial parse should persist table sizes");
        }

        fs::write(
            &saved_vars_file,
            r#"
                TEST_SV = {
                    child = {
                        k1 = true,
                    },
                }
            "#,
        )
        .expect("rewrite saved variables");

        {
            let mut lua = env.rilua_mut();
            let mut manager = SavedVariablesManager::with_storage_dir(dir.path().to_path_buf());
            manager
                .init_for_addon(lua.state_mut(), "Large", &["TEST_SV".to_string()], &[])
                .expect("second parse should use persisted table sizes");

            let state = lua.state_mut();
            let root = get_global(state, "TEST_SV");
            let child = table_get_static(state, root, "child");
            let Val::Table(child_ref) = child else {
                panic!("TEST_SV.child should be a table");
            };
            let child_table = state.gc.tables.get(child_ref).unwrap();
            assert_eq!(child_table.hash_size(), 16);
        }
    }
}
