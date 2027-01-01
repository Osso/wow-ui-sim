//! Explicit host observations for client, session, player and presentation status.
//! Empty inputs do not assert native login defaults or determine native policy.
#[cfg(not(feature = "client-wrath"))]
use super::expansion_display::ExpansionDisplayRecord;
use std::collections::BTreeSet;

#[derive(Debug, Default, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PlayTimeStatus {
    #[default]
    Normal,
    Partial,
    Exhausted,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct GlobalObservations {
    pub dual_wield_allowed: bool,
    pub dual_wield_penalty: bool,
    pub ignore_dual_wield_weapon: bool,
    pub show_reset_instances: bool,
    pub maps_with_difficulty_change: BTreeSet<u32>,
    pub current_map_difficulty_change_allowed: bool,
    pub console_active: bool,
    pub jailers_tower_level: u32,
    pub native_realm_id: u32,
    pub show_expansion_upgrade_banner: bool,
    pub max_warband_group_count: Option<u32>,
    pub upgrade_expansion_level: Option<u32>,
    #[cfg(not(feature = "client-wrath"))]
    pub expansion_display_records: Option<Vec<ExpansionDisplayRecord>>,
    pub os_locale: String,
    pub parental_kick_seconds: Option<f64>,
    pub taxi_benchmark_mode: bool,
    pub collision_enabled: bool,
    pub tournament_realm: bool,
    pub account_secured: Option<bool>,
    pub play_time_status: PlayTimeStatus,
    pub billing_time_rested: u32,
    pub played_seconds: Option<(u32, u32)>,
    pub special_splash_screen: bool,
    pub splash_frame_allowed: bool,
    pub character_newly_boosted: bool,
    pub party_lfg_backfill_allowed: bool,
    pub cpu_bound: Option<bool>,
    pub pvp_gear_stat_rules: bool,
    pub show_islands_weekly_poi: bool,
    pub player_difficulty_change: Option<(bool, bool)>,
    pub lfd_role_restrictions: std::collections::BTreeMap<u32, [bool; 3]>,
    /// INFERRED R88h114: item IDs with supplied profession-bag classification.
    #[cfg(not(feature = "client-wrath"))]
    pub profession_bag_item_ids: BTreeSet<u32>,
    #[cfg(modern_retail_api)]
    pub platform_handheld: bool,
    #[cfg(modern_retail_api)]
    pub display_raid_roles_in_social_frame: bool,
    /// INFERRED session-local preference (LocalizationDocumentation.lua:140,164).
    pub european_numbers: bool,
}

#[cfg(modern_retail_api)]
impl GlobalObservations {
    /// What `CanDualWield` returns.
    pub(crate) fn allows_dual_wield(&self) -> bool {
        self.dual_wield_allowed
    }
}

#[cfg(not(feature = "client-wrath"))]
impl GlobalObservations {
    /// The display catalog that replaces the client's records.
    pub fn expansion_display_records(&self) -> Option<&[ExpansionDisplayRecord]> {
        self.expansion_display_records.as_deref()
    }
}
