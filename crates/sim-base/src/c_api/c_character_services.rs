pub mod display_model;

/// Host-supplied state queried by `C_CharacterServices`.
#[derive(Debug, Default, Clone)]
pub struct CharacterServicesState {
    /// Active character-upgrade boost type id, or `None` when no boost
    /// purchase is pending. Retail values include 5 for the level-60 boost.
    pub active_upgrade_boost_type: Option<i32>,
    /// Active class-trial boost type id, or `None` when no trial is running.
    pub active_class_trial_boost_type: Option<i32>,
    /// True when the queued-upgrade GUID's type bits are nonzero.
    pub queued_upgrade_guid_type_nonzero: bool,
    /// R54 local session request, independent of active purchase/trial services.
    pub automatic_boost_type: Option<i32>,
    /// Independent optional GUID; ordinary valid GUID strings are retained.
    pub automatic_boost_character_guid: Option<String>,
    /// Host-provided trial-boost availability for Retail.
    pub trial_boost_enabled: bool,
    /// Host-supplied live-region character-copy eligibility.
    pub live_character_copy_enabled: bool,
    /// Host-supplied live-region list discovery eligibility.
    pub live_character_list_enabled: bool,
    /// Host-supplied live-region account-data copy eligibility.
    pub live_account_copy_enabled: bool,
    /// Host-supplied live-region key-bindings copy eligibility.
    pub live_key_bindings_copy_enabled: bool,
    /// Supplied offline character-service presentation.
    pub display_inputs: display_model::ServiceDisplayInputs,
}

impl CharacterServicesState {
    /// Explicit host notification for the verified realm-disconnect clear.
    /// The simulator has no native network callback wiring or Lua endpoint here.
    /// Logout and direct-screen boot are not realm-disconnect notifications.
    pub fn on_realm_disconnect(&mut self) {
        self.automatic_boost_type = None;
    }
}
