//! Fallible shutdown shared by GUI close, Lua Quit, logout and UI reload.

use super::env::WowLuaEnv;
use super::state::{LuaErrorRecord, SimState};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::saved_variables::SavedVariablesManager;
use crate::{Error, Result};
use rilua::{LuaApiMut, Val};
use std::collections::BTreeMap;

pub(crate) enum SessionLifecycle {
    Active,
    Incomplete(String),
    /// The addon data that the completed session did not save.
    Finished(Option<String>),
}

/// How the UI environment ends.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum SessionEnd {
    Reload,
    /// Return to the character selection.
    Logout,
    ClientClose,
}

/// Addons that a closing environment does not save, with the reason.
type SaveExclusions = BTreeMap<String, String>;

/// Result of one save of a closing environment.
struct SessionSave {
    /// The addons and files that were not saved, with the reason.
    unsaved: Option<String>,
    layout_saved: bool,
}

pub(super) struct ShutdownState {
    in_world: bool,
    #[cfg(feature = "client-wrath")]
    protected_actions: bool,
    #[cfg(feature = "client-wrath")]
    mirror_timers: Vec<super::state::MirrorTimer>,
}

impl SimState {
    pub(crate) fn mark_addon_initialization_failed(
        &mut self,
        addon: impl Into<String>,
        message: impl Into<String>,
    ) {
        self.addon_initialization_failures
            .insert(addon.into(), message.into());
    }

    pub(crate) fn mark_addon_initialized(&mut self, addon: &str) {
        self.addon_initialization_failures.remove(addon);
    }

    pub(crate) fn record_addon_initialization_errors_since(&mut self, first_record: usize) {
        let errors: Vec<_> = self
            .lua_error_records
            .iter()
            .skip(first_record)
            .cloned()
            .collect();
        for error in errors {
            match error.addon_name {
                Some(addon) if addon != "__BuiltIn" => {
                    self.mark_addon_initialization_failed(addon, error.message);
                }
                _ => {
                    self.session_lifecycle = SessionLifecycle::Incomplete(format!(
                        "UI initialization callback failed: {}",
                        error.message
                    ));
                }
            }
        }
    }
}

impl WowLuaEnv {
    /// Protect an owner's uninitialized globals until it is disabled or initialized again.
    pub fn mark_addon_initialization_failed(
        &self,
        addon: impl Into<String>,
        message: impl Into<String>,
    ) {
        self.state
            .borrow_mut()
            .mark_addon_initialization_failed(addon, message);
    }

    pub fn mark_addon_initialized(&self, addon: &str) {
        self.state.borrow_mut().mark_addon_initialized(addon);
    }

    /// Attribute current initialization errors without treating historical diagnostics as failures.
    pub fn record_addon_initialization_errors_since(&self, first_record: usize) {
        self.state
            .borrow_mut()
            .record_addon_initialization_errors_since(first_record);
    }

    /// A partially reconstructed environment may only be repaired, reloaded or closed.
    pub fn is_ui_environment_usable(&self) -> bool {
        matches!(
            self.state.borrow().session_lifecycle,
            SessionLifecycle::Active
        )
    }

    /// Finish callbacks and save once. The error of a completed session names the data
    /// that was not saved; an intact environment can retry an attempt that did not complete.
    pub fn finalize_session(
        &mut self,
        saved_vars: &mut Option<SavedVariablesManager>,
    ) -> Result<()> {
        let incomplete = match &self.state.borrow().session_lifecycle {
            SessionLifecycle::Finished(unsaved) => return completed_result(unsaved.clone()),
            SessionLifecycle::Incomplete(error) => Some(error.clone()),
            SessionLifecycle::Active => None,
        };
        if let Some(error) = incomplete {
            // The Edit Mode state is not part of the Lua environment that failed.
            self.save_edit_mode_changes();
            return Err(Error::Other(error));
        }
        let shutdown_state = self.capture_shutdown_state();
        let saved = self.save_final_session(saved_vars);
        self.save_edit_mode_changes();
        let unsaved = match saved {
            Ok(unsaved) => unsaved,
            Err(error) => {
                self.restore_shutdown_state(shutdown_state);
                return Err(error);
            }
        };
        self.state.borrow_mut().session_lifecycle = SessionLifecycle::Finished(unsaved.clone());
        completed_result(unsaved)
    }

    /// Save the changed Edit Mode parts; a failure is logged.
    pub fn save_edit_mode_changes(&self) {
        let rule_14 =
            crate::c_api::c_edit_mode_cache::game_rule_14_active(self.rilua_mut().state_mut());
        self.state.borrow_mut().save_edit_mode_changes(rule_14);
    }

    fn save_final_session(
        &self,
        saved_vars: &mut Option<SavedVariablesManager>,
    ) -> Result<Option<String>> {
        let exclusions = self.fire_shutdown_and_collect_exclusions(SessionEnd::ClientClose)?;
        let Some(manager) = saved_vars else {
            return Ok(None);
        };
        self.collect_on_demand_addons(manager);
        Ok(self.save_healthy_addons(manager, &exclusions)?.unsaved)
    }

    /// Give the addons that loaded during the game to the manager of the session.
    pub(super) fn collect_on_demand_addons(&self, manager: &mut SavedVariablesManager) {
        if let Some(loaded) = &mut self.state.borrow_mut().on_demand_saved_variables {
            let next = loaded.for_on_demand_addons();
            manager.absorb(std::mem::replace(&mut **loaded, next));
        }
    }

    /// Finish the shutdown callbacks and collect the owners that must not be saved.
    /// An error means that no addon data may be saved.
    fn fire_shutdown_and_collect_exclusions(&self, end: SessionEnd) -> Result<SaveExclusions> {
        let first_error = self.state.borrow().lua_error_records.len();
        let mut exclusions = self.failed_owners();
        let shutdown = self.fire_shutdown_events(end);
        self.ensure_ui_environment_usable()?;
        if let Err(error) = shutdown {
            let state = self.state.borrow();
            let records = &state.lua_error_records[first_error..];
            let Some(failed) = callback_owners(records) else {
                return Err(error);
            };
            exclusions.extend(failed);
        }
        exclusions.extend(self.failed_owners());
        Ok(exclusions)
    }

    fn failed_owners(&self) -> SaveExclusions {
        let state = self.state.borrow();
        if state.save_failed_addons {
            return SaveExclusions::new();
        }
        state
            .addon_initialization_failures
            .iter()
            .map(|(addon, reason)| (addon.clone(), reason.clone()))
            .collect()
    }

    /// The save rule of Quit and ReloadUI: write each healthy owner and readable scope.
    fn save_healthy_addons(
        &self,
        manager: &SavedVariablesManager,
        exclusions: &SaveExclusions,
    ) -> Result<SessionSave> {
        let saved = manager.save_all_excluding(self.rilua_mut().state_mut(), |addon| {
            exclusions.contains_key(addon)
        })?;
        let failed_inputs = manager.failed_inputs();
        #[cfg(feature = "client-wrath")]
        let layout_saved = exclusions.is_empty() && failed_inputs.is_empty();
        #[cfg(not(feature = "client-wrath"))]
        let layout_saved = false;
        #[cfg(feature = "client-wrath")]
        if layout_saved {
            super::placed_frames::save(self, manager)?;
        }
        let unsaved = self.describe_unsaved(manager, exclusions, failed_inputs);
        log_session_save(&saved, unsaved.as_deref());
        Ok(SessionSave {
            unsaved,
            layout_saved,
        })
    }

    /// Name the enabled owners and files that were not saved, with the reason.
    fn describe_unsaved(
        &self,
        manager: &SavedVariablesManager,
        exclusions: &SaveExclusions,
        failed_inputs: Vec<(String, String)>,
    ) -> Option<String> {
        let registered = manager.registered_addons();
        let state = self.state.borrow();
        let enabled = |name: &str| {
            let addon = state.addons.iter().find(|addon| addon.folder_name == name);
            addon.is_none_or(|addon| addon.enabled)
        };
        let owners = exclusions
            .iter()
            .filter(|(addon, _)| registered.contains(addon) && enabled(addon))
            .map(|(addon, reason)| format!("{addon}: {reason}"));
        let inputs = failed_inputs
            .into_iter()
            .filter(|(addon, _)| enabled(addon))
            .map(|(_, reason)| reason);
        let unsaved: Vec<_> = owners.chain(inputs).collect();
        (!unsaved.is_empty()).then(|| unsaved.join("; "))
    }

    pub(super) fn ensure_ui_environment_usable(&self) -> Result<()> {
        match &self.state.borrow().session_lifecycle {
            SessionLifecycle::Incomplete(error) => Err(Error::Other(error.clone())),
            SessionLifecycle::Finished(_) => {
                Err(Error::Other("session is already finalized".into()))
            }
            SessionLifecycle::Active => Ok(()),
        }
    }

    pub(super) fn capture_shutdown_state(&self) -> ShutdownState {
        let state = self.state.borrow();
        ShutdownState {
            in_world: state.in_world,
            #[cfg(feature = "client-wrath")]
            protected_actions: state.reload_allows_protected_actions,
            #[cfg(feature = "client-wrath")]
            mirror_timers: state.world.mirror_timers.clone(),
        }
    }

    pub(super) fn restore_shutdown_state(&self, saved: ShutdownState) {
        let mut state = self.state.borrow_mut();
        state.in_world = saved.in_world;
        #[cfg(feature = "client-wrath")]
        {
            state.reload_allows_protected_actions = saved.protected_actions;
            state.world.mirror_timers = saved.mirror_timers;
        }
    }

    /// Close the UI before a new one replaces it: save the addon data, or discard the
    /// data of a UI that failed. Returns whether the placed-frame layout was written.
    pub(super) fn close_replaced_ui(
        &self,
        saved_vars: &mut Option<SavedVariablesManager>,
        end: SessionEnd,
    ) -> Result<bool> {
        if self.is_ui_environment_usable() {
            return self.save_replaced_ui(saved_vars, end);
        }
        if let Some(manager) = saved_vars {
            self.collect_on_demand_addons(manager);
            manager.discard_lua_environment();
        }
        Ok(false)
    }

    fn save_replaced_ui(
        &self,
        saved_vars: &mut Option<SavedVariablesManager>,
        end: SessionEnd,
    ) -> Result<bool> {
        let exclusions = self.fire_shutdown_and_collect_exclusions(end);
        let Some(manager) = saved_vars else {
            return Ok(false);
        };
        self.collect_on_demand_addons(manager);
        let Ok(exclusions) = exclusions else {
            manager.discard_lua_environment();
            return Ok(false);
        };
        let save = self.save_healthy_addons(manager, &exclusions)?;
        manager.retire_lua_environment_excluding(|addon| exclusions.contains_key(addon));
        Ok(save.layout_saved)
    }

    fn fire_shutdown_events(&self, end: SessionEnd) -> Result<()> {
        let previous_errors = self.state.borrow().lua_errors.len();
        // docs/specs/loading-screen-events.md
        if end == SessionEnd::Reload && self.state.borrow().in_world {
            self.fire_event("LOADING_SCREEN_ENABLED")?;
        }
        if ACTIVE == ClientProfile::Wrath {
            self.fire_wrath_reload_shutdown()?;
        } else {
            self.fire_shared_shutdown(end == SessionEnd::ClientClose)?;
        }
        // Normal event delivery reports callback errors and continues other listeners.
        // Keep that behavior while preventing a failed shutdown from producing a save.
        let state = self.state.borrow();
        if let Some(error) = state.lua_errors.get(previous_errors) {
            return Err(Error::Other(format!(
                "session shutdown callback failed: {error}"
            )));
        }
        Ok(())
    }

    /// VERIFIED order on Retail, Mists and Forever (answer 621). See
    /// docs/specs/saved-variables-native-evidence.md#shutdown-evidence.
    fn fire_shared_shutdown(&self, closing_client: bool) -> Result<()> {
        let was_in_world = std::mem::take(&mut self.state.borrow_mut().in_world);
        if was_in_world {
            self.fire_event("PLAYER_LEAVING_WORLD")?;
        }
        self.fire_event_with_args("ADDONS_UNLOADING", &[Val::Bool(closing_client)])?;
        self.fire_event("PLAYER_LOGOUT")
    }
}

fn completed_result(unsaved: Option<String>) -> Result<()> {
    match unsaved {
        Some(unsaved) => Err(Error::Other(format!("SavedVariables not saved: {unsaved}"))),
        None => Ok(()),
    }
}

/// The addons whose callbacks failed, or `None` when a failure has no addon owner.
fn callback_owners(records: &[LuaErrorRecord]) -> Option<SaveExclusions> {
    if records.is_empty() {
        return None;
    }
    records
        .iter()
        .map(|record| match &record.addon_name {
            Some(owner) if owner != "__BuiltIn" => Some((owner.clone(), record.message.clone())),
            _ => None,
        })
        .collect()
}

fn log_session_save(saved: &[String], unsaved: Option<&str>) {
    let saved = saved.join(", ");
    crate::logging::eprintln_elapsed(&format!("[wow-sim] SavedVariables saved: {saved}"));
    if let Some(unsaved) = unsaved {
        crate::logging::eprintln_elapsed(&format!("[wow-sim] SavedVariables not saved: {unsaved}"));
    }
}

#[cfg(test)]
#[path = "env_lifecycle_tests.rs"]
mod tests;
