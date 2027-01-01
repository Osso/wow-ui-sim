use crate::screen::ScreenKind;

/// Resolved host connection inputs. Product gates are supplied independently;
/// false defaults describe an empty host scenario, not product configuration.
#[derive(Clone, Debug)]
pub struct PtrConnectionState {
    pub aurora_state: i32,
    pub connected_to_wow: bool,
    pub connection_object_needs_connect: bool,
    pub pending_connect: bool,
    pub wow_queue: bool,
    pub realm_list_present: bool,
    pub realm_list_available: bool,
    pub waiting_for_realm_list: bool,
    pub rule_sets_enabled: bool,
    pub waiting_for_rule_sets: bool,
    pub super_district_enabled: bool,
    pub super_district_choice_pending: bool,
    pub keeping_character_list_on_realm_join: bool,
}

impl Default for PtrConnectionState {
    fn default() -> Self {
        Self {
            aurora_state: 1,
            connected_to_wow: false,
            connection_object_needs_connect: false,
            pending_connect: false,
            wow_queue: false,
            realm_list_present: false,
            realm_list_available: false,
            waiting_for_realm_list: false,
            rule_sets_enabled: false,
            waiting_for_rule_sets: false,
            super_district_enabled: false,
            super_district_choice_pending: false,
            keeping_character_list_on_realm_join: false,
        }
    }
}

impl PtrConnectionState {
    /// Explicit simulator boot fixture, not a native connection/reset callback.
    pub(crate) fn for_screen(screen: ScreenKind) -> Self {
        Self {
            connected_to_wow: screen != ScreenKind::Login,
            ..Self::default()
        }
    }
}
