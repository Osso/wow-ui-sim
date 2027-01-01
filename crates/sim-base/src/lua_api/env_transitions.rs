use super::globals::real::session_exit::LogoutState;
use super::state::SimState;
use crate::c_api::c_login::{LAST_CHARACTER_GUID, character_roster};
use crate::client_profile::ACTIVE;
use crate::screen::ScreenKind;

impl SimState {
    /// The character of the oldest accepted request enters the world. The list that the
    /// player saw and the chosen row stay for the next character selection.
    pub fn enter_world_from_list(&mut self) {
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

    pub fn return_to_character_list(&mut self) {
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
