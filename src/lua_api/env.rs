//! WoW Lua environment.

use super::env_convert::{FromRiluaResults, unpack_eval_results};
use super::env_init::{init_builtin_frames, init_lua_state};
use super::state::SimState;
use crate::Result;
use crate::font::WowFontSystem;
use crate::lua_api::methods::{
    borrow_state_mut, create_string, registry_get, registry_set, table_set,
};
use crate::xml::{clear_templates, register_intrinsic_templates};
use rilua::vm::state::LuaState;
use rilua::{LuaApi, LuaApiMut, LuaResult, Val};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const EVAL_RESULTS_REGISTRY_KEY: &str = "__wow_eval_results";

/// Allocate the next opaque timer id for this environment.
///
/// Native WoW has one timer-id space per client. Each `WowLuaEnv` is a
/// separate simulated client, so the counter lives in `SimState` instead of a
/// process-global static that parallel environments would share.
pub(crate) fn next_timer_id(state: &mut LuaState) -> LuaResult<u64> {
    Ok(borrow_state_mut(state)?.allocate_timer_id())
}

#[derive(Clone)]
pub(crate) struct WowLuaAppData {
    pub(crate) sim_state: Rc<RefCell<SimState>>,
    pub(crate) lua: Option<Rc<RefCell<rilua::Lua>>>,
    pub(crate) font_system: Option<Rc<RefCell<WowFontSystem>>>,
    pub(crate) host_input_depth: Cell<usize>,
    /// Sticky dirty bit for rebuilding `SimState::on_update_frames` from
    /// registry handler caches when incremental sync could not borrow state.
    pub(crate) on_update_cache_dirty: bool,
    /// Pre-interned handles for the hot-literal whitelist. Populated by
    /// `HotLiteralRegistry::install` during bootstrap (Track 1 sub-item 2).
    /// `None` on a fresh VM before the register-globals pass runs.
    pub(crate) hot_literals: Option<crate::lua_api::hot_literals::HotLiteralHandles>,
    /// Frozen slot vector for the Track 3 global-slot fast path.
    /// Populated by `global_slots::install` at the end of
    /// `init_lua_state`. `None` on a fresh VM before bootstrap runs.
    pub(crate) global_slots: Option<crate::lua_api::global_slots::GlobalSlotTable>,
    pub(crate) addon_modules: Option<sim_addon_source::ModuleRegistry>,
    /// The helpers of the generated XML chunks. The registry owns them;
    /// `loader_script_bindings::register_all` sets both.
    pub(crate) xml_helpers: Option<[Val; 6]>,
}

impl WowLuaAppData {
    pub(crate) fn new(sim_state: Rc<RefCell<SimState>>) -> Self {
        Self {
            sim_state,
            lua: None,
            font_system: None,
            host_input_depth: Cell::new(0),
            on_update_cache_dirty: true,
            hot_literals: None,
            global_slots: None,
            addon_modules: None,
            xml_helpers: None,
        }
    }
}

/// The WoW Lua environment.
pub struct WowLuaEnv {
    pub(crate) lua: Rc<RefCell<rilua::Lua>>,
    pub(crate) state: Rc<RefCell<SimState>>,
    reload_loader: Option<Rc<ReloadLoader>>,
    bootstrap_kind: BootstrapKind,
    host_world_entry_identity: bool,
    post_startup_exec_hook: RefCell<Option<Box<dyn FnOnce(&WowLuaEnv)>>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BootstrapKind {
    Initial,
    Reload,
    HostWorldEntry,
}

type ReloadLoader =
    dyn Fn(&WowLuaEnv, &mut Option<crate::saved_variables::SavedVariablesManager>) -> Result<()>;

impl Drop for WowLuaEnv {
    fn drop(&mut self) {
        if let Ok(state) = self.state.try_borrow() {
            crate::lua_errors::print_suppressed_error_summary(&state);
        }
        clear_app_data_handles(&self.lua);
    }
}

impl WowLuaEnv {
    /// Create a new WoW Lua environment with the API initialized.
    pub fn new() -> Result<Self> {
        Self::new_with_session_storage(None, crate::screen::ScreenKind::Game)
    }

    /// Replace the host-provided quest log and map-task snapshots before loading addons.
    /// Completion, descriptions, and objective progress are independent of active membership.
    pub fn supply_quest_scenario(&self, scenario: super::state::QuestScenario) -> Result<()> {
        scenario.validate()?;
        let mut sim = self.state.borrow_mut();
        sim.quest_log = scenario.accepted_quest_ids;
        sim.quest_watch_types = crate::c_api::seed_quest_watch_types(&scenario.entries);
        sim.quest_log_entries.world_quest_watches.clear();
        sim.quest_log_entries.quest_distances.clear();
        sim.quest_log_entries.pending_task_rewards.clear();
        sim.quest_log_entries.currency_reward_choices.clear();
        sim.quest_log_entries.entries = scenario.entries;
        sim.quest_log_entries.map_tasks = Some(scenario.map_tasks);
        sim.quest_log_entries.completed_quest_ids = scenario.completed;
        sim.quest_log_entries.quest_descriptions = scenario.descriptions;
        sim.quest_log_entries.objective_narratives.clear();
        sim.quest_log_entries.objective_progress = scenario.objectives;
        sim.quest_log_entries.item_drop_tooltips.clear();
        sim.selected_quest_log_id = None;
        Ok(())
    }

    /// Set a deterministic script-watchdog timeout for behavioral tests.
    pub fn set_script_watchdog_timeout_for_tests(&self, timeout: std::time::Duration) {
        self.state.borrow_mut().script_watchdog_timeout_override = Some(timeout);
    }

    /// Prepare screen-specific bootstrap defaults before `set_screen_mode` runs.
    /// This does not change the runtime screen state.
    pub fn new_for_screen(screen: crate::screen::ScreenKind) -> Result<Self> {
        Self::new_with_session_storage(None, screen)
    }

    /// Select writable session storage before CVars and Lua-backed models load.
    pub fn with_session_wtf_path(path: std::path::PathBuf) -> Result<Self> {
        Self::new_with_session_storage(Some(path), crate::screen::ScreenKind::Game)
    }

    /// Select session storage and screen-specific bootstrap defaults.
    /// This does not change the runtime screen state.
    pub fn with_session_wtf_path_for_screen(
        path: std::path::PathBuf,
        screen: crate::screen::ScreenKind,
    ) -> Result<Self> {
        Self::new_with_session_storage(Some(path), screen)
    }

    fn new_with_session_storage(
        session_wtf_path: Option<std::path::PathBuf>,
        bootstrap_screen: crate::screen::ScreenKind,
    ) -> Result<Self> {
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
            crate::forever_spell_runtime::initialize().map_err(crate::Error::Other)?;
        }
        crate::logging::eprintln_elapsed("[Startup] WowLuaEnv::new begin");
        let state = timed_startup_phase("SimState::default complete", || {
            Rc::new(RefCell::new(match session_wtf_path {
                Some(path) => SimState::with_session_wtf_path(path),
                None => SimState::default(),
            }))
        });
        crate::logging::init_process_start_time(state.borrow().start_time);

        let lua = timed_startup_phase("rilua VM created", || {
            Rc::new(RefCell::new(Self::new_rilua(Rc::clone(&state))))
        });

        timed_startup_phase("builtin frames initialized", || init_builtin_frames(&state));
        timed_startup_phase("template registry cleared", clear_templates);
        timed_startup_phase(
            "intrinsic templates registered",
            register_intrinsic_templates,
        );
        timed_startup_phase("initial app_data lua handle installed", || {
            install_app_data_lua_handle(&lua, &lua)
        });

        timed_startup_phase("init_lua_state complete", || {
            let mut lua_ref = lua.borrow_mut();
            init_lua_state(&mut lua_ref, Rc::clone(&state), bootstrap_screen)
        })?;

        let env = Self {
            lua,
            state,
            reload_loader: None,
            bootstrap_kind: BootstrapKind::Initial,
            host_world_entry_identity: false,
            post_startup_exec_hook: RefCell::new(None),
        };
        env.install_final_runtime_globals();
        crate::c_api::owned_stock::accept_stock(&mut env.state.borrow_mut());
        crate::logging::eprintln_elapsed("[Startup] WowLuaEnv::new complete");
        Ok(env)
    }

    /// Schedule work immediately before the post-startup exec-lua script.
    pub fn set_post_startup_exec_hook(&self, hook: impl FnOnce(&WowLuaEnv) + 'static) {
        *self.post_startup_exec_hook.borrow_mut() = Some(Box::new(hook));
    }

    pub(super) fn run_post_startup_exec_hook(&self) {
        let hook = self.post_startup_exec_hook.borrow_mut().take();
        if let Some(hook) = hook {
            hook(self);
        }
    }

    /// Register the launch-specific addon bootstrap used by every UI reload.
    pub fn set_reload_loader(
        &mut self,
        loader: impl Fn(
            &WowLuaEnv,
            &mut Option<crate::saved_variables::SavedVariablesManager>,
        ) -> Result<()>
        + 'static,
    ) {
        self.reload_loader = Some(Rc::new(loader));
    }

    /// A selected host roster identity takes precedence over initial WTF seeding.
    /// The configured SavedVariables/import source itself is not retargeted.
    pub fn has_host_world_entry_identity(&self) -> bool {
        self.host_world_entry_identity
    }

    /// Distinguish the host handover from initial input import and ReloadUI.
    pub fn is_host_world_entry_bootstrap(&self) -> bool {
        self.bootstrap_kind == BootstrapKind::HostWorldEntry
    }

    /// Service UI reconstruction after the owner has released all Lua borrows.
    /// Host world entry uses the same startup loader as the launch and ReloadUI.
    pub fn service_ui_transition(
        &mut self,
        saved_vars: &mut Option<crate::saved_variables::SavedVariablesManager>,
    ) -> Result<bool> {
        if self.service_world_entry(saved_vars)? {
            return Ok(true);
        }
        self.service_reload(saved_vars)
    }

    /// Host transition; native login sequence UNKNOWN (R74).
    /// VM reconstruction, owner cadence and identity precedence here are policy,
    /// not a model of native Glue lifetime, loading events or login payloads.
    fn service_world_entry(
        &mut self,
        saved_vars: &mut Option<crate::saved_variables::SavedVariablesManager>,
    ) -> Result<bool> {
        if !self.state.borrow().glue_login.has_world_entry_request() {
            return Ok(false);
        }
        if matches!(
            self.state.borrow().session_lifecycle,
            super::env_lifecycle::SessionLifecycle::Finished
        ) {
            return Err(crate::Error::Other("session is already finalized".into()));
        }
        let loader = self.reload_loader.clone().ok_or_else(|| {
            crate::Error::Other("host world entry requires a startup loader".into())
        })?;
        {
            let mut state = self.state.borrow_mut();
            let record = state
                .glue_login
                .take_world_entry_request()
                .expect("owner checked the pending request without running Lua");
            state.set_screen_kind(crate::screen::ScreenKind::Game);
            state.player.name = record.account.character_name;
            state.player.surname =
                (!record.account.surname.is_empty()).then_some(record.account.surname);
            state.player.realm_name = Some(record.account.realm_name);
            state.session_lifecycle = super::env_lifecycle::SessionLifecycle::Incomplete(
                "host world entry reconstruction did not complete".into(),
            );
        }
        self.bootstrap_kind = BootstrapKind::HostWorldEntry;
        self.host_world_entry_identity = true;
        if let Some(manager) = saved_vars {
            manager.discard_lua_environment();
        }
        let result = (|| {
            self.rebuild_lua_environment()?;
            self.state.borrow_mut().session_lifecycle =
                super::env_lifecycle::SessionLifecycle::Active;
            loader(self, saved_vars)?;
            self.load_saved_binding_sets();
            self.ensure_ui_environment_usable()
        })();
        if let Err(error) = &result {
            self.state.borrow_mut().session_lifecycle =
                super::env_lifecycle::SessionLifecycle::Incomplete(format!(
                    "host world entry reconstruction failed: {error}"
                ));
        }
        result.map(|()| true)
    }

    /// Headless owners settle the same Game startup after servicing a transition.
    pub fn service_headless_ui_transition(
        &mut self,
        saved_vars: &mut Option<crate::saved_variables::SavedVariablesManager>,
    ) -> Result<bool> {
        let rebuilt = self.service_ui_transition(saved_vars)?;
        if rebuilt {
            crate::startup::settle_headless_startup(self);
        }
        Ok(rebuilt)
    }

    /// Supply completion/readiness without implementing account-data networking.
    pub fn set_account_cvar_chunk_ready(&self, chunk: usize, ready: bool) -> Result<()> {
        let mut state = self.state.borrow_mut();
        let Some(value) = state.account_cvar_chunks_ready.get_mut(chunk) else {
            return Err(crate::Error::Other(format!(
                "unknown account CVar chunk {chunk}"
            )));
        };
        *value = ready;
        drop(state);
        self.dispatch_ready_account_variables()
    }

    pub(crate) fn register_account_variables_callback(&self) -> Result<()> {
        self.state.borrow_mut().account_cvar_callback_pending = true;
        self.dispatch_ready_account_variables()
    }

    fn dispatch_ready_account_variables(&self) -> Result<()> {
        let dispatch = {
            let mut state = self.state.borrow_mut();
            let ready = state.account_cvar_chunks_ready.iter().all(|ready| *ready);
            let dispatch = crate::client_profile::ACTIVE
                == crate::client_profile::ClientProfile::Wrath
                && state.account_cvar_callback_pending
                && ready;
            if dispatch {
                state.account_cvar_callback_pending = false;
            }
            dispatch
        };
        if dispatch {
            self.fire_event("VARIABLES_LOADED")?;
        }
        Ok(())
    }

    /// Service a deferred request only after the caller has released all Lua borrows.
    pub fn service_reload(
        &mut self,
        saved_vars: &mut Option<crate::saved_variables::SavedVariablesManager>,
    ) -> Result<bool> {
        let eligible = {
            let state = self.state.borrow();
            let cinematic_blocks = crate::client_profile::ACTIVE
                == crate::client_profile::ClientProfile::Wrath
                && state.cinematic_active;
            state.ui_reload_requested && !cinematic_blocks
        };
        if !eligible {
            return Ok(false);
        }
        self.state.borrow_mut().ui_reload_requested = false;
        if matches!(
            self.state.borrow().session_lifecycle,
            super::env_lifecycle::SessionLifecycle::Finished
        ) {
            return Err(crate::Error::Other("session is already finalized".into()));
        }
        let shutdown_state = self.capture_shutdown_state();
        let result = self.reload_session(saved_vars);
        if result.is_err() && self.is_ui_environment_usable() {
            self.restore_shutdown_state(shutdown_state);
        }
        result.map(|()| true)
    }

    fn reload_session(
        &mut self,
        saved_vars: &mut Option<crate::saved_variables::SavedVariablesManager>,
    ) -> Result<()> {
        #[cfg(feature = "client-wrath")]
        let mut layout_saved = false;
        if self.is_ui_environment_usable() {
            #[cfg(feature = "client-wrath")]
            {
                layout_saved = self.save_before_reload(saved_vars)?;
            }
            #[cfg(not(feature = "client-wrath"))]
            self.save_before_reload(saved_vars)?;
        } else if let Some(manager) = saved_vars {
            manager.discard_lua_environment();
        }
        self.state.borrow_mut().session_lifecycle =
            super::env_lifecycle::SessionLifecycle::Incomplete(
                "UI reconstruction did not complete".into(),
            );
        let rebuilt = self.reconstruct_session(
            saved_vars,
            #[cfg(feature = "client-wrath")]
            layout_saved,
        );
        if let Err(error) = &rebuilt {
            self.mark_reload_reconstruction_failed(&error.to_string());
        }
        rebuilt
    }

    fn mark_reload_reconstruction_failed(&self, error: &str) {
        self.state.borrow_mut().session_lifecycle =
            super::env_lifecycle::SessionLifecycle::Incomplete(format!(
                "ReloadUI reconstruction failed: {error}"
            ));
    }

    // Collects per-addon save exclusions from shutdown errors; no new errors discards outputs.
    pub(super) fn fire_shutdown_and_collect_exclusions(
        &self,
        first_error: usize,
        exclusions: &mut std::collections::HashSet<String>,
    ) -> bool {
        let shutdown = self.fire_shutdown_events(false);
        let mut discard_current_outputs = !self.is_ui_environment_usable();
        if shutdown.is_err() {
            let state = self.state.borrow();
            let records = &state.lua_error_records[first_error..];
            discard_current_outputs |= records.is_empty();
            for record in records {
                match &record.addon_name {
                    Some(owner) if owner != "__BuiltIn" => {
                        exclusions.insert(owner.clone());
                    }
                    _ => discard_current_outputs = true,
                }
            }
        }
        discard_current_outputs
    }

    fn reconstruct_session(
        &mut self,
        saved_vars: &mut Option<crate::saved_variables::SavedVariablesManager>,
        #[cfg(feature = "client-wrath")] layout_saved: bool,
    ) -> Result<()> {
        self.bootstrap_kind = BootstrapKind::Reload;
        self.rebuild_lua_environment()?;
        self.state.borrow_mut().session_lifecycle = super::env_lifecycle::SessionLifecycle::Active;
        self.run_reload_loader(saved_vars)?;
        self.ensure_ui_environment_usable()?;
        #[cfg(feature = "client-wrath")]
        if let Some(manager) = saved_vars {
            // Recovery may have no previous layout. A normal reload must read the
            // snapshot it just wrote; existing unreadable/invalid files still fail.
            let path = manager.character_storage_dir().join("layout-local.txt");
            if !layout_saved
                && matches!(std::fs::symlink_metadata(&path), Err(error)
                    if error.kind() == std::io::ErrorKind::NotFound)
            {
                return Ok(());
            }
            super::placed_frames::load(self, manager)?;
        }
        Ok(())
    }

    /// The saved binding sets come after the UI files (answer 189).
    fn load_saved_binding_sets(&self) {
        self.state.borrow_mut().keybindings.load_saved_sets();
    }

    fn run_reload_loader(
        &mut self,
        saved_vars: &mut Option<crate::saved_variables::SavedVariablesManager>,
    ) -> Result<()> {
        if let Some(loader) = self.reload_loader.clone() {
            loader(self, saved_vars)?;
        }
        self.load_saved_binding_sets();
        // VERIFIED (answer 183): Retail keeps the long script limit until the
        // PLAYER_ENTERING_WORLD handlers return; Mists selects its runtime limit before that
        // event. The Mists value there is UNKNOWN, so the clients without the Retail 12 API
        // keep their limit of the event.
        if !crate::client_profile::ACTIVE.shares_retail_12_api() {
            self.state.borrow_mut().startup_script_watchdog_phase = false;
        }
        Ok(())
    }

    pub(super) fn fire_wrath_reload_shutdown(&self) -> Result<()> {
        if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
            return Ok(());
        }
        self.state.borrow_mut().reload_allows_protected_actions = true;
        self.fire_event("PLAYER_REGEN_ENABLED")?;
        let leaving_world = self.state.borrow().in_world;
        if leaving_world {
            {
                let mut state = self.state.borrow_mut();
                state.in_world = false;
                state.world.mirror_timers.clear();
            }
            self.fire_event("PLAYER_LEAVING_WORLD")?;
        }
        self.fire_event("PLAYER_LOGOUT")
    }

    /// One-shot command owners settle a rebuilt UI before observing output.
    pub fn service_headless_reload(
        &mut self,
        saved_vars: &mut Option<crate::saved_variables::SavedVariablesManager>,
    ) -> Result<bool> {
        let reloaded = self.service_reload(saved_vars)?;
        if reloaded {
            crate::startup::settle_headless_startup(self);
        }
        Ok(reloaded)
    }

    fn rebuild_lua_environment(&mut self) -> Result<()> {
        let font_system = self
            .lua
            .borrow()
            .state()
            .app_data::<WowLuaAppData>()
            .and_then(|data| data.font_system.clone());
        let fresh_lua = Rc::new(RefCell::new(Self::new_rilua(Rc::clone(&self.state))));
        clear_app_data_handles(&self.lua);
        {
            let mut state = self.state.borrow_mut();
            state.discard_ui_environment();
            state.ui_reloaded = self.bootstrap_kind == BootstrapKind::Reload;
        }
        let old_lua = std::mem::replace(&mut self.lua, fresh_lua);
        drop(old_lua);
        clear_templates();
        register_intrinsic_templates();
        init_builtin_frames(&self.state);
        install_app_data_lua_handle(&self.lua, &self.lua);
        let bootstrap_screen = self.state.borrow().screen_kind;
        init_lua_state(
            &mut self.lua.borrow_mut(),
            Rc::clone(&self.state),
            bootstrap_screen,
        )?;
        self.install_final_runtime_globals();
        if let Some(font_system) = font_system {
            self.set_font_system(font_system);
        }
        Ok(())
    }

    fn install_final_runtime_globals(&self) {
        timed_startup_phase("final app_data lua handle installed", || {
            install_app_data_lua_handle(&self.lua, &self.lua)
        });
        timed_startup_phase("initial screen globals installed", || {
            self.install_initial_screen_size_globals()
        });
    }

    fn new_rilua(state: Rc<RefCell<SimState>>) -> rilua::Lua {
        let mut lua = rilua::Lua::new().expect("failed to create rilua Lua state");
        let named_nil_global_calls = match crate::client_profile::ACTIVE {
            crate::client_profile::ClientProfile::Wrath
            | crate::client_profile::ClientProfile::Mists
            | crate::client_profile::ClientProfile::Era
            | crate::client_profile::ClientProfile::Anniversary => true,
            crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever => false,
        };
        lua.state_mut()
            .set_named_nil_global_calls(named_nil_global_calls);
        lua.state_mut().set_app_data(WowLuaAppData::new(state));
        lua
    }

    /// Apply a host-owned CVar update and run its registered callbacks.
    pub fn set_native_cvar(&self, name: &str, value: &str) -> Result<()> {
        let mut lua = self.lua.borrow_mut();
        super::globals::set_cvar_verb::set_native_cvar(lua.state_mut(), name, value)
            .map_err(crate::Error::from)
    }

    /// Execute Lua code.
    pub fn exec(&self, code: &str) -> Result<()> {
        self.exec_rilua(code)?;
        Ok(())
    }

    /// Borrow the active rilua VM.
    pub fn lua(&self) -> std::cell::Ref<'_, rilua::Lua> {
        self.rilua()
    }

    /// Execute Lua code with a custom chunk name (for better error messages and debugstack).
    pub fn exec_named(&self, code: &str, name: &str) -> Result<()> {
        self.exec_rilua_named(code, name)?;
        Ok(())
    }

    /// Execute Lua code and return the result.
    pub fn eval<T: FromRiluaResults>(&self, code: &str) -> Result<T> {
        {
            let mut lua = self.lua.borrow_mut();
            let state = lua.state_mut();
            registry_set(state, EVAL_RESULTS_REGISTRY_KEY, Val::Nil);
        }
        let body = Self::normalize_eval_body(code);
        let wrapped = format!(
            "local function __wow_eval()\n{body}\nend\ndebug.getregistry().{EVAL_RESULTS_REGISTRY_KEY} = {{ __wow_eval() }}"
        );
        let exec_result = self.exec_rilua(&wrapped);
        let packed_results = {
            let mut lua = self.lua.borrow_mut();
            let state = lua.state_mut();
            let packed = registry_get(state, EVAL_RESULTS_REGISTRY_KEY);
            registry_set(state, EVAL_RESULTS_REGISTRY_KEY, Val::Nil);
            packed
        };
        exec_result?;
        let lua = self.lua.borrow();
        let results = unpack_eval_results(lua.state(), packed_results)?;
        T::from_results(lua.state(), results)
    }

    fn normalize_eval_body(code: &str) -> String {
        let trimmed = code.trim();
        if trimmed.is_empty() {
            return String::new();
        }
        if Self::looks_like_lua_expression(trimmed) {
            format!("return {trimmed}")
        } else {
            code.to_string()
        }
    }

    fn looks_like_lua_expression(code: &str) -> bool {
        if code.contains('\n') || code.contains(';') {
            return false;
        }
        let lower = code.trim_start().to_ascii_lowercase();
        !matches!(
            lower.split_whitespace().next().unwrap_or_default(),
            "return" | "local" | "if" | "for" | "while" | "repeat" | "do" | "function"
        )
    }

    /// Create a Lua string value on the active rilua VM.
    pub fn lua_string(&self, text: &str) -> Val {
        let mut lua = self.lua.borrow_mut();
        create_string(lua.state_mut(), text)
    }

    /// A Lua string for a literal. The collector never frees it, so it can go to more than one
    /// script, for example the button name of a click.
    pub fn lua_string_static(&self, text: &'static str) -> Val {
        super::methods::create_string_static(self.lua.borrow_mut().state_mut(), text)
    }

    /// Run a full GC cycle then re-enable the incremental collector.
    ///
    /// Pairs with [`Self::gc_stop`] to bracket bootstrap / addon-load
    /// allocations. The full collection drops transients allocated
    /// while the collector was paused; `gc_restart` resets the debt
    /// threshold so the incremental collector resumes normally.
    pub fn gc_restart_after_bootstrap(&self) -> crate::Result<()> {
        use rilua::LuaApiMut;
        let mut lua = self.lua.borrow_mut();
        lua.gc_collect()?;
        lua.gc_restart();
        Ok(())
    }

    /// Populate the `__addon_names` registry table mapping addon index → folder name.
    pub fn sync_addon_names_to_lua(&self) {
        let addon_names = {
            let state = self.state.borrow();
            state
                .addons
                .iter()
                .map(|addon| addon.folder_name.clone())
                .collect::<Vec<_>>()
        };

        let mut lua = self.lua.borrow_mut();
        let state = lua.state_mut();
        let table = registry_get(state, "__addon_names");
        for (index, addon_name) in addon_names.iter().enumerate() {
            let addon_name_val = create_string(state, addon_name);
            table_set(state, table, &index.to_string(), addon_name_val);
            if let Val::Table(table_ref) = table
                && let Some(table) = state.gc.tables.get_mut(table_ref)
            {
                let _ = table.raw_set(
                    Val::Num(index as f64),
                    addon_name_val,
                    &state.gc.string_arena,
                );
            }
        }
    }

    /// Restore globals that EnvironmentCleanup nil'd but later addons need.
    pub fn restore_post_cleanup_globals(&self) {
        let mut lua = self.rilua_mut();
        let _ = super::workarounds::restore_post_cleanup_globals(&mut lua, Rc::clone(&self.state));
    }

    pub fn sync_string_metatable_to_global_string(&self) {
        let mut lua = self.rilua_mut();
        let _ = super::env_init::sync_string_metatable_to_global_string(&mut lua);
    }

    /// Apply post-load workarounds for Blizzard code that depends on
    /// unimplemented engine features (AnimationGroups, EditMode, etc.).
    pub fn apply_post_load_workarounds(&self) {
        let start_time = self.state().borrow().start_time;
        let log = |message: &str| {
            eprintln!("{} {}", crate::logging::elapsed_prefix(start_time), message);
        };

        log("[Startup] apply_post_load_workarounds: begin");
        super::workarounds::apply(self);
        log("[Startup] apply_post_load_workarounds: workarounds complete");
        self.restore_post_cleanup_globals();
        log("[Startup] apply_post_load_workarounds: globals restored");
        #[cfg(feature = "retail-12-1-0")]
        crate::ptr::compat_bootstrap::apply_post_load(self);
        #[cfg(feature = "retail-12-1-0")]
        log("[Startup] apply_post_load_workarounds: patch 12.1 compatibility restored");
        let _ = self.exec(
            "rawset(_G, 'seterrorhandler', debug.newsecurefunction(rawget(_G, 'seterrorhandler')))",
        );
        log("[Startup] apply_post_load_workarounds: seterrorhandler restored");
    }

    pub fn apply_runtime_addon_load_workarounds(&self, addon_name: &str) {
        super::workarounds::apply_for_runtime_addon_load(&self.loader_env(), addon_name);
    }

    /// Apply workarounds that must run after startup events.
    pub fn apply_post_event_workarounds(&self) {
        if !self
            .state()
            .borrow_mut()
            .mark_post_event_workarounds_applied()
        {
            return;
        }
        super::workarounds::apply_post_event(self);
    }
}

fn timed_startup_phase<T>(label: &str, action: impl FnOnce() -> T) -> T {
    let phase_start = std::time::Instant::now();
    let result = action();
    crate::logging::eprintln_elapsed(&format!(
        "[Startup] {label} in {:.2?}",
        phase_start.elapsed()
    ));
    result
}

fn install_app_data_lua_handle(lua: &Rc<RefCell<rilua::Lua>>, handle: &Rc<RefCell<rilua::Lua>>) {
    let mut lua_ref = lua.borrow_mut();
    let app_data = lua_ref
        .state_mut()
        .app_data_mut::<WowLuaAppData>()
        .expect("WowLuaEnv rilua app_data should always exist");
    app_data.lua = Some(Rc::clone(handle));
}

fn clear_app_data_handles(lua: &Rc<RefCell<rilua::Lua>>) {
    let Ok(mut lua_ref) = lua.try_borrow_mut() else {
        return;
    };

    let Some(app_data) = lua_ref.state_mut().app_data_mut::<WowLuaAppData>() else {
        return;
    };

    app_data.lua = None;
    app_data.font_system = None;
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[path = "env_world_entry_tests.rs"]
mod world_entry_tests;

#[cfg(test)]
mod tests {
    use super::WowLuaEnv;
    use std::rc::Rc;

    #[test]
    fn drop_releases_rilua_vm() {
        let session = tempfile::tempdir().unwrap();
        let env = WowLuaEnv::with_session_wtf_path(session.path().to_path_buf()).expect("env");
        let weak_lua = Rc::downgrade(&env.lua);

        drop(env);

        assert!(
            weak_lua.upgrade().is_none(),
            "WowLuaEnv must not leave a self-cycle through rilua app_data"
        );
    }
}
