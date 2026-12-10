/// `MajorFactionData` row returned by `C_MajorFactions.GetMajorFactionData`
/// for a single faction. Drives `ReputationStatusBarMixin:Update` when the
/// watched faction is a major faction (Dragonflight Renown style bar).
#[derive(Clone, Debug, Default)]
pub struct MajorFactionData {
    pub description: String,
    pub highlights: Vec<RenownHighlightInfo>,
    pub bounty_set_id: i32,
    pub use_journey_unlock_toast: bool,
    /// Forever-only supplied toast visibility policy.
    pub hide_renown_level_up_toast: bool,
    pub renown_track_level_effect_id: Option<i32>,
    pub player_companion_id: Option<i32>,
    pub faction_id: i64,
    pub should_display_as_journey: bool,
    pub should_use_journey_reward_track: bool,
    pub name: String,
    pub expansion_filter: i32,
    pub max_level: i32,
    #[cfg(feature = "client-wowforever")]
    pub progression: Option<ProgressionCaps>,
    pub renown_level: i32,
    pub renown_reputation_earned: i32,
    pub renown_level_threshold: i32,
    pub ui_priority: i32,
    pub is_unlocked: bool,
    pub unlock_description: Option<String>,
    pub celebration_sound_kit: i32,
    pub renown_fanfare_sound_kit_id: i32,
    pub texture_kit: String,
    /// Optional GlobalColor row, including a present zero packed word.
    pub faction_font_color: Option<FactionFontColor>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactionFontColor {
    pub base_tag: String,
    pub argb: u32,
}

#[derive(Clone, Debug, Default)]
pub struct RenownHighlightInfo {
    pub title: String,
    pub description: String,
    pub level: i32,
}

/// Host-supplied weekly progression caps and cumulative reputation thresholds.
#[cfg(feature = "client-wowforever")]
#[derive(Clone, Debug, Default)]
pub struct ProgressionCaps {
    pub previous_week_max: i32,
    pub current_week_max: i32,
    pub week_number: i32,
    pub total_reputation_by_level: std::collections::BTreeMap<i32, i32>,
}
