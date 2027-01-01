//! Addon loading internals.

pub mod nil_symbol_reports;
use super::error::LoadError;
use super::file_diagnostics::record_file_diagnostic;
use super::file_diagnostics::uses_wrath_file_diagnostics;
use super::{LoadResult, LoadTiming};
use crate::lua_api::state::SimState;
use crate::toc::TocFile;
use rilua::Val;
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::Path;
use std::rc::Rc;

/// Context for loading addon files (name, private table, and addon root for path resolution).
pub struct AddonContext<'a> {
    pub name: &'a str,
    pub table: Val,
    /// Addon root directory for fallback path resolution
    pub addon_root: &'a Path,
    /// Whether this addon uses the secure Lua environment (UseSecureEnvironment: 1)
    pub use_secure_env: bool,
    /// Whether to taint code with the addon name (false for Blizzard base UI).
    pub taint: bool,
}

pub struct LoadingAddonGuard {
    pub state: Rc<RefCell<SimState>>,
    pub addon_idx: u16,
    pub entered: bool,
    /// This guard counts in `SimState::finished_addon_loads`.
    pub finished: bool,
    pub secure_env: bool,
    pub previous_secure_env: Option<bool>,
}

pub struct LoadingEnvironmentGuard {
    pub state: Rc<RefCell<SimState>>,
    pub previous_secure_env: Option<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnvironmentPass {
    Normal,
    Bootstrap,
    Secure,
    SecureDependency,
}

impl EnvironmentPass {
    pub fn use_secure_env(self, ctx: &AddonContext<'_>) -> bool {
        match self {
            Self::Normal | Self::Bootstrap => ctx.use_secure_env,
            Self::Secure | Self::SecureDependency => true,
        }
    }

    pub fn skips_explicit_environment(self) -> bool {
        self == Self::SecureDependency
    }

    pub fn is_secure_load(self) -> bool {
        matches!(self, Self::Secure | Self::SecureDependency)
    }
}

impl LoadingAddonGuard {
    pub fn addon_index(&self) -> u16 {
        self.addon_idx
    }

    /// Mark the addon loaded. This ends the load depth of its entry: `ADDON_LOADED` comes after it.
    pub fn commit_loaded(&mut self) {
        let mut state = self.state.borrow_mut();
        if self.entered && !self.finished {
            state.finished_addon_loads += 1;
            self.finished = true;
        }
        if let Some(addon) = state.addons.get_mut(self.addon_idx as usize) {
            if self.secure_env {
                addon.secure_loaded = true;
            } else {
                addon.loaded = true;
            }
        }
    }
}

impl Drop for LoadingAddonGuard {
    fn drop(&mut self) {
        let mut state = self.state.borrow_mut();
        state.loading_addon_secure_env = self.previous_secure_env;
        if !self.entered {
            return;
        }

        state
            .global_publications
            .retain(|(addon_index, _)| *addon_index != self.addon_idx);
        state
            .secure_global_publications
            .retain(|(addon_index, _)| *addon_index != self.addon_idx);
        state
            .pending_nested_addon_diagnostics
            .remove(&self.addon_idx);
        let position = state
            .loading_addon_stack
            .iter()
            .rposition(|addon_idx| *addon_idx == self.addon_idx)
            .expect("active addon load must remain in the loading stack");
        state.loading_addon_stack.remove(position);
        state.finished_addon_loads -= usize::from(self.finished);
        state.loading_addon_index = state.loading_addon_stack.last().copied();
    }
}

impl Drop for LoadingEnvironmentGuard {
    fn drop(&mut self) {
        self.state.borrow_mut().loading_addon_secure_env = self.previous_secure_env;
    }
}

impl<'a> AddonContext<'a> {
    #[cfg(any(test, debug_assertions, feature = "test-support"))]
    pub fn new<L>(
        _lua: L,
        name: &'a str,
        table: Val,
        addon_root: &'a Path,
        use_secure_env: bool,
        taint: bool,
    ) -> crate::Result<Self> {
        Ok(Self {
            name,
            table,
            addon_root,
            use_secure_env,
            taint,
        })
    }
}

pub fn empty_load_result(toc: &TocFile) -> LoadResult {
    LoadResult {
        name: toc.name.clone(),
        lua_files: 0,
        xml_files: 0,
        timing: LoadTiming::default(),
        warnings: Vec::new(),
        nil_symbol_observations: Vec::new(),
        missing_requirements: Vec::new(),
    }
}

pub fn addon_folder_name(toc: &TocFile) -> &str {
    toc.addon_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&toc.name)
}

pub fn enter_secure_load_path(
    secure: bool,
    secure_load_path: &mut HashSet<String>,
    folder_name: &str,
) -> bool {
    !secure || secure_load_path.insert(folder_name.to_string())
}

pub fn leave_secure_load_path(
    secure: bool,
    secure_load_path: &mut HashSet<String>,
    folder_name: &str,
) {
    if secure {
        secure_load_path.remove(folder_name);
    }
}

pub fn secure_dependency_names(
    toc: &TocFile,
    screen: crate::screen::ScreenKind,
) -> Vec<(String, bool)> {
    toc.optional_deps_for_screen(screen)
        .into_iter()
        .map(|name| (name, false))
        .chain(
            toc.dependencies_for_screen(screen)
                .into_iter()
                .map(|name| (name, true)),
        )
        .collect()
}

pub fn finish_secure_dependency_requests(
    result: &mut LoadResult,
    dependency: &str,
    required: bool,
    ordinary_result: Result<(), LoadError>,
    secure_result: Result<LoadResult, LoadError>,
) -> Result<(), LoadError> {
    let secure_result =
        record_dependency_result(result, dependency, required, secure_result, "secure");
    match ordinary_result {
        Ok(()) => secure_result,
        Err(ordinary_error) => {
            if let Err(secure_error) = secure_result {
                tracing::warn!(
                    "Secure dependency {dependency} request also failed after ordinary request: {secure_error}"
                );
            }
            Err(ordinary_error)
        }
    }
}

pub fn secure_dependency_pass(
    ordinary_loaded: bool,
    dependency_uses_secure_env: bool,
) -> EnvironmentPass {
    if ordinary_loaded || !dependency_uses_secure_env {
        EnvironmentPass::SecureDependency
    } else {
        EnvironmentPass::Secure
    }
}

pub fn read_secure_dependency_toc(
    cache: &crate::toc::TocCache,
    addon_root: &Path,
    dependency: &str,
    required: bool,
    screen: crate::screen::ScreenKind,
) -> Result<Option<Rc<TocFile>>, LoadError> {
    let Some(path) = super::find_toc_file(&addon_root.join(dependency)) else {
        return Ok(None);
    };
    let toc = match cache.get(&path) {
        Ok(toc) => toc,
        Err(error) if required => return Err(LoadError::Toc(error)),
        Err(error) => {
            tracing::warn!("Cannot read optional secure dependency {dependency}: {error}");
            return Ok(None);
        }
    };
    // StoreUI's optional Plunderstorm dependency is screen-eligible in Game,
    // but must not publish its mode constants in standard Retail.
    match (
        toc.allows_screen(screen),
        toc.is_game_type_restricted(),
        required,
    ) {
        (false, _, true) => Err(LoadError::DepWrongActiveInterface(dependency.to_owned())),
        (true, true, true) => Err(LoadError::DepWrongGameType(dependency.to_owned())),
        (true, false, _) => Ok(Some(toc)),
        _ => Ok(None),
    }
}

pub fn record_dependency_result(
    parent: &mut LoadResult,
    dependency: &str,
    required: bool,
    result: Result<LoadResult, LoadError>,
    pass: &str,
) -> Result<(), LoadError> {
    match result {
        Ok(nested) if required => append_dependency_result(parent, nested),
        Ok(nested) => log_optional_dependency_result(parent, dependency, nested),
        Err(error) if required => return Err(error),
        Err(error) => {
            tracing::warn!("Optional secure dependency {dependency} {pass} load failed: {error}")
        }
    }
    Ok(())
}

fn append_dependency_result(parent: &mut LoadResult, dependency: LoadResult) {
    parent.timing.accumulate(&dependency.timing);
    parent.extend_diagnostics(dependency.diagnostics());
}

fn log_optional_dependency_result(parent: &mut LoadResult, dependency: &str, result: LoadResult) {
    parent.timing.accumulate(&result.timing);
    for warning in result.warnings {
        tracing::warn!("Optional secure dependency {dependency}: {warning}");
    }
    for observation in result.nil_symbol_observations {
        tracing::warn!("Optional secure dependency {dependency}: {observation}");
    }
    for requirement in result.missing_requirements {
        tracing::warn!("Optional secure dependency {dependency}: {requirement}");
    }
}

pub fn update_addon_metadata(
    state: &mut SimState,
    addon_idx: u16,
    folder_name: &str,
    toc: &TocFile,
) {
    let Some(addon) = state.addons.get_mut(addon_idx as usize) else {
        return;
    };

    addon.addon_dir = Some(toc.addon_dir.clone());
    addon.title = toc
        .metadata
        .get("Title")
        .cloned()
        .unwrap_or_else(|| folder_name.to_string());
    addon.notes = toc.metadata.get("Notes").cloned().unwrap_or_default();
    addon.enabled = true;
    addon.load_on_demand = toc.is_load_on_demand();
    addon.use_secure_env = toc.is_secure_env();
    addon.metadata = toc.metadata.clone();
    addon.dependencies = toc.dependencies();
    addon.default_enabled = toc.default_enabled();
}

pub fn is_blizzard_addon(toc: &TocFile) -> bool {
    // Blizzard UI source can come from a repo symlink or the CASC cache, so
    // path shape is not a security signal. Retail marks Blizzard UI TOCs with
    // AllowLoad, while a few secure-only Blizzard helpers only advertise
    // UseSecureEnvironment.
    toc.loads_as_blizzard_code()
}

pub fn normalize_toc_relative_path(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    let mut segments: Vec<&str> = Vec::new();
    for segment in raw.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    segments.join("/")
}

/// Workaround (2686d181a7): RaidWarningFrame's OnLoad calls EditModeSystemMixin,
/// which Blizzard_EditMode.toc loads only with `AllowLoadEnvironment Global`.
/// Native secure-env handling of that OnLoad is UNKNOWN; retire with evidence.
pub fn is_secure_raid_warning_frame_xml(
    ctx: &AddonContext<'_>,
    pass: EnvironmentPass,
    file_rel: &Path,
) -> bool {
    pass.use_secure_env(ctx)
        && ctx.name == "Blizzard_RaidWarning"
        && file_rel == Path::new("RaidWarning.xml")
}

pub fn addon_file_context<'a>(
    toc: &TocFile,
    ctx: &AddonContext<'a>,
    index: usize,
    pass: EnvironmentPass,
) -> AddonContext<'a> {
    AddonContext {
        name: ctx.name,
        table: ctx.table,
        addon_root: ctx.addon_root,
        use_secure_env: file_uses_secure_env(toc, ctx, index, pass),
        taint: ctx.taint,
    }
}

pub fn file_uses_secure_env(
    toc: &TocFile,
    ctx: &AddonContext<'_>,
    index: usize,
    pass: EnvironmentPass,
) -> bool {
    toc.file_use_secure_env(index)
        .unwrap_or_else(|| pass.use_secure_env(ctx))
}

/// The binding file of the active client in `Blizzard_FrameXML`. Wrath has its own FrameXML loader.
pub fn profile_binding_file() -> Option<&'static str> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => Some("Bindings_Standard.xml"),
        ClientProfile::WowForever => Some("Bindings_Camelot.xml"),
        ClientProfile::Mists => Some("Bindings_Mists.xml"),
        ClientProfile::Era | ClientProfile::Anniversary => Some("Bindings_Vanilla.xml"),
        ClientProfile::Wrath => None,
    }
}

pub fn warn_missing_addon_file(warnings: &mut Vec<String>, ctx: &AddonContext<'_>, file: &Path) {
    if uses_wrath_file_diagnostics() && file.extension().is_some_and(|ext| ext == "xml") {
        record_file_diagnostic(warnings, ctx, file, "Couldn't open");
    } else {
        warnings.push(format!(
            "{}: IO error: No such file or directory (os error 2)",
            file.display()
        ));
    }
}

pub fn copy_owned_secure_types(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    use crate::lua_api::globals::security::publish_secure_env_key_if_vacant;
    use crate::lua_api::methods::{create_table, table_get_static};
    let owner = table_get_static(state, Val::Table(state.global), "SecureTypes");
    let Val::Table(owner) = owner else {
        return Err(rilua::runtime_error(
            "Blizzard SecureTypes owner did not publish a table",
        ));
    };
    let entries = state
        .gc
        .tables
        .get(owner)
        .expect("rooted SecureTypes table")
        .hash_entries();
    let copy = create_table(state);
    state.push(copy);
    let result = copy_secure_type_factories(state, copy, entries)
        .and_then(|()| publish_secure_env_key_if_vacant(state, "SecureTypes", copy));
    state.pop();
    result.map(|_| ())
}

fn copy_secure_type_factories(
    state: &mut rilua::vm::state::LuaState,
    copy: Val,
    entries: Vec<(Val, Val)>,
) -> rilua::LuaResult<()> {
    let Val::Table(reference) = copy else {
        unreachable!("new table")
    };
    let table = state
        .gc
        .tables
        .get_mut(reference)
        .expect("new SecureTypes table");
    for (key, factory) in entries {
        table.raw_set(key, factory, &state.gc.string_arena)?;
    }
    Ok(())
}
