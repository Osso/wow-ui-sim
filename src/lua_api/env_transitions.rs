//! The changes between the character selection and the world.

use super::env::{BootstrapKind, ReloadLoader, WowLuaEnv};
use super::env_lifecycle::{SessionEnd, SessionLifecycle};
use super::globals::real::session_exit::LogoutState;
use super::state::SimState;
use crate::c_api::c_login::{LAST_CHARACTER_GUID, character_roster};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::saved_variables::SavedVariablesManager;
use crate::screen::ScreenKind;
use crate::{Error, Result};
use std::rc::Rc;

impl SimState {
    /// The character of the oldest accepted request enters the world. The list that the
    /// player saw and the chosen row stay for the next character selection.
    fn enter_world_from_list(&mut self) {
        let Some(record) = self.glue_login.take_world_entry_request() else {
            return;
        };
        character_roster::edit_roster(self);
        if self.glue_login.selected_character_index >= 0 {
            self.glue_login.saved_character_index = Some(self.glue_login.selected_character_index);
        }
        if ACTIVE.has_classic_glue() {
            self.cvars
                .set_temporary(LAST_CHARACTER_GUID, &record.account.wow_account_guid);
        }
        self.set_screen_kind(ScreenKind::Game);
        self.become_character(record.account);
    }

    fn return_to_character_list(&mut self) {
        self.logout = LogoutState::None;
        self.update_played_character();
        self.set_screen_kind(ScreenKind::CharacterSelect);
        self.glue_login.forget_character_list_request();
    }

    /// The list shows the level that the played character has reached.
    fn update_played_character(&mut self) {
        let login = &mut self.glue_login;
        let Some(index) = login.saved_character_index else {
            return;
        };
        let slot = login.characters.get_mut(index as usize);
        if let Some(record) = slot.and_then(|slot| slot.record.as_mut())
            && record.account.character_name == self.player.name
        {
            record.account.character_level = self.player.level;
        }
    }
}

impl WowLuaEnv {
    /// Host transition; native login sequence UNKNOWN (R74).
    /// VM reconstruction, owner cadence and identity precedence here are policy,
    /// not a model of native Glue lifetime, loading events or login payloads.
    pub(super) fn service_world_entry(
        &mut self,
        saved_vars: &mut Option<SavedVariablesManager>,
    ) -> Result<bool> {
        if !self.state.borrow().glue_login.has_world_entry_request() {
            return Ok(false);
        }
        let loader = self.transition_loader("host world entry")?;
        self.state.borrow_mut().enter_world_from_list();
        self.host_world_entry_identity = true;
        if let Some(manager) = saved_vars {
            manager.discard_lua_environment();
        }
        self.bootstrap_kind = BootstrapKind::HostWorldEntry;
        self.start_replacement_ui("host world entry", loader, saved_vars)?;
        Ok(true)
    }

    /// The host leaves the world after `Logout` or `ForceLogout`. The old UI gets the events
    /// of a logout and is saved; then the character selection starts.
    pub(super) fn service_logout(
        &mut self,
        saved_vars: &mut Option<SavedVariablesManager>,
    ) -> Result<bool> {
        if self.state.borrow().logout != LogoutState::Due {
            return Ok(false);
        }
        if ACTIVE == ClientProfile::Wrath {
            // BLOCKED: the pinned Wrath interface source has no character selection.
            let mut state = self.state.borrow_mut();
            state.logout = LogoutState::None;
            state.is_logged_in = false;
            return Ok(false);
        }
        let loader = self.transition_loader("logout")?;
        let shutdown_state = self.capture_shutdown_state();
        if let Err(error) = self.close_replaced_ui(saved_vars, SessionEnd::Logout) {
            self.restore_shutdown_state(shutdown_state);
            self.state.borrow_mut().logout = LogoutState::None;
            return Err(error);
        }
        self.save_edit_mode_changes();
        self.state.borrow_mut().return_to_character_list();
        self.bootstrap_kind = BootstrapKind::Logout;
        self.start_replacement_ui("logout", loader, saved_vars)?;
        Ok(true)
    }

    fn transition_loader(&self, transition: &str) -> Result<Rc<ReloadLoader>> {
        if matches!(
            self.state.borrow().session_lifecycle,
            SessionLifecycle::Finished(_)
        ) {
            return Err(Error::Other("session is already finalized".into()));
        }
        self.reload_loader
            .clone()
            .ok_or_else(|| Error::Other(format!("{transition} requires a startup loader")))
    }

    /// Replace the Lua environment and load the UI of the current screen.
    fn start_replacement_ui(
        &mut self,
        transition: &str,
        loader: Rc<ReloadLoader>,
        saved_vars: &mut Option<SavedVariablesManager>,
    ) -> Result<()> {
        self.state.borrow_mut().session_lifecycle =
            SessionLifecycle::Incomplete(format!("{transition} reconstruction did not complete"));
        let result = self.load_replacement_ui(loader, saved_vars);
        if let Err(error) = &result {
            self.state.borrow_mut().session_lifecycle = SessionLifecycle::Incomplete(format!(
                "{transition} reconstruction failed: {error}"
            ));
        }
        result
    }

    fn load_replacement_ui(
        &mut self,
        loader: Rc<ReloadLoader>,
        saved_vars: &mut Option<SavedVariablesManager>,
    ) -> Result<()> {
        self.rebuild_lua_environment()?;
        self.state.borrow_mut().session_lifecycle = SessionLifecycle::Active;
        loader(self, saved_vars)?;
        self.load_saved_binding_sets();
        self.ensure_ui_environment_usable()
    }
}
