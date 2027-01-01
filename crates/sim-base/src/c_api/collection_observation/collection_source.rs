#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppearanceDetails {
    pub source_is_collected_permanent: bool,
    pub source_is_collected_conditional: bool,
    pub meets_transmog_player_condition: bool,
    pub appearance_has_any_non_level_requirements: bool,
    pub appearance_meets_non_level_requirements: bool,
    pub appearance_is_usable: bool,
    pub source_is_known: bool,
    pub can_display_on_player: bool,
    pub is_any_source_valid_for_player: bool,
}

impl AppearanceDetails {
    /// A source without conditions: usable, and known when it is collected.
    pub fn unconditional(collected: bool) -> Self {
        Self {
            source_is_collected_permanent: collected,
            source_is_collected_conditional: false,
            meets_transmog_player_condition: true,
            appearance_has_any_non_level_requirements: false,
            appearance_meets_non_level_requirements: true,
            appearance_is_usable: true,
            source_is_known: collected,
            can_display_on_player: true,
            is_any_source_valid_for_player: true,
        }
    }
}
