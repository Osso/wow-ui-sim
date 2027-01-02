//! Mythic+, scenario, and death-recap substate types.

use std::collections::HashMap;
use std::time::Duration;

/// One affix in the active Mythic+ season. Drives
/// `C_MythicPlus.GetCurrentAffixes`.
#[derive(Debug, Clone)]
pub struct MythicPlusAffix {
    /// Dungeon Journal affix id (e.g. 9 = Tyrannical).
    pub id: i32,
    /// Season in which this affix rotates.
    pub season_id: i32,
}

/// Weekly best result for a specific Mythic+ map. Drives
/// `C_MythicPlus.GetWeeklyBestForMap`.
#[derive(Debug, Clone)]
pub struct MythicPlusWeeklyBest {
    /// Challenge-mode dungeon id.
    pub map_challenge_mode_id: i32,
    /// Keystone level completed this week.
    pub level: i32,
    /// Completion time in seconds.
    pub duration_sec: i32,
    /// Mythic+ score contribution for this run.
    pub score: f64,
    #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
    pub completion_date: Option<crate::c_api::c_mythic_plus_calendar::CalendarTime>,
    #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
    pub affix_ids: Vec<i32>,
    #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
    pub members: Vec<crate::c_api::c_mythic_plus_calendar::MythicPlusMember>,
}

/// One completed or in-progress Mythic+ run. Drives
/// `C_MythicPlus.GetRunHistory`.
#[derive(Debug, Clone)]
pub struct MythicPlusRun {
    /// Challenge-mode dungeon id.
    pub map_challenge_mode_id: i32,
    /// Keystone level.
    pub level: i32,
    /// True when the run was completed in time.
    pub completed: bool,
    /// Season the run belongs to.
    pub season: i32,
    /// Run score contribution.
    pub run_score: f64,
    /// Whether this run is from the current week.
    pub this_week: bool,
    /// Completion time in seconds.
    pub duration_sec: i32,
    #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
    pub completion_date: Option<crate::c_api::c_mythic_plus_calendar::CalendarTime>,
    /// The medal that the server gives: 0 is none, 5 the fastest limit. `None` is not supplied.
    #[cfg(feature = "client-mists")]
    pub medal: Option<i32>,
}

/// The cached client-side keystone context of the player: the challenge-mode
/// entry the player owns that carries the keystone field marker.
///
/// The client searches a player-owned collection for such an entry and keeps the
/// first match; with no player, or with no qualifying entry, there is no context
/// at all (Q3 decomp, proved). `None` models that absent context, and both
/// `GetOwnedKeystoneLevel` and `GetOwnedKeystoneChallengeMapID` then publish
/// nothing.
#[derive(Debug, Clone, Copy)]
pub struct OwnedKeystone {
    /// Keystone level carried by the context.
    pub level: i32,
    /// `ChallengeModeID` carried by the context.
    pub challenge_map_id: i32,
}

/// Backing state for `C_MythicPlus.*` probes.
#[derive(Debug, Clone)]
pub struct MythicPlusState {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub score_links: crate::c_api::c_mythic_plus::score_links::ScoreLinks,
    pub leaver_warning_deadline: u32,
    /// Active affixes for the current weekly rotation.
    pub current_affixes: Vec<MythicPlusAffix>,
    /// Current M+ season id (e.g. 14 = Dragonflight Season 4).
    pub current_season: i32,
    /// Retail/Forever default to the inferred newest season; other profiles keep 0.
    pub display_season_id: i32,
    pub display_season_expansion: Option<i32>,
    /// Expansion-local number drawn by the Challenges title, not a DB2 row ID.
    pub ui_season_number: Option<i32>,
    pub milestone_season_id: i32,
    pub reward_season_id: i32,
    pub last_weekly_best: Option<(i32, i32)>,
    /// Cached keystone context of the key the player currently owns.
    /// `None` = no context (nothing published); `Some` with a zero field models
    /// the proved "context present, no matching field" arm that publishes `0`.
    pub owned_keystone: Option<OwnedKeystone>,
    /// Run history for the player.
    pub run_history: Vec<MythicPlusRun>,
    /// Per-map weekly best, keyed by mapChallengeModeID.
    pub weekly_best_per_map: HashMap<i32, MythicPlusWeeklyBest>,
    #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
    pub season_best_per_map:
        HashMap<i32, (Option<MythicPlusWeeklyBest>, Option<MythicPlusWeeklyBest>)>,
    /// INFERRED R88ev (native evidence pending): last admitted map-info request time.
    pub last_map_info_request_at: Option<Duration>,
    /// INFERRED: whether the current season offers Mythic+ queues.
    pub season_active: bool,
    /// Whether a Mythic+ run is currently in progress.
    pub is_active: bool,
    /// Whether the weekly Mythic+ reward is available to claim.
    pub is_weekly_reward_available: bool,
}

fn default_display_season() -> i32 {
    // The tracked season maps of Retail 12.1.5.70783 and PTR 12.1.7.70668 are the same.
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        sim_data::mythic_plus_season_maps::NEWEST_DISPLAY_SEASON_ID as i32
    } else {
        0
    }
}

impl Default for MythicPlusState {
    fn default() -> Self {
        Self {
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            score_links: Default::default(),
            display_season_expansion: None,
            leaver_warning_deadline: 0,
            current_affixes: vec![MythicPlusAffix {
                id: 9,
                season_id: 14,
            }],
            current_season: 14,
            display_season_id: default_display_season(),
            // INFERRED: Midnight Season 1 in Retail; no supplied Forever title season.
            ui_season_number: cfg!(feature = "retail-12-1-5").then_some(1),
            milestone_season_id: 0,
            reward_season_id: 0,
            last_weekly_best: None,
            owned_keystone: None,
            run_history: Vec::new(),
            weekly_best_per_map: HashMap::new(),
            #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
            season_best_per_map: HashMap::new(),
            last_map_info_request_at: None,
            season_active: crate::client_profile::ACTIVE.shares_retail_12_api(),
            is_active: false,
            is_weekly_reward_available: false,
        }
    }
}

/// One step within an active scenario. Drives
/// `C_ScenarioInfo.GetScenarioStepInfo(stepID)`.
#[derive(Debug, Clone)]
pub struct ScenarioStep {
    /// Scenario step id (1-based index used by `GetScenarioStepInfo`).
    pub step_id: i32,
    /// Display title shown in the scenario tracker.
    pub title: String,
    /// Longer description shown in the step panel.
    pub description: String,
    /// Number of objectives/criteria for this step.
    pub num_criteria: i32,
    /// Whether this step has been completed.
    pub completed: bool,
    /// True when this is an optional bonus step.
    pub is_bonus_step: bool,
    /// Quest rewarded upon completing a bonus step, if any.
    /// Drives `C_ScenarioInfo.GetScenarioBonusStepRewardQuestID`.
    pub bonus_reward_quest_id: Option<i32>,
}

/// Backing state for `C_ScenarioInfo.*` probes.
/// `in_scenario` defaults to false (no active scenario).
#[derive(Debug, Clone)]
pub struct ScenarioState {
    /// Whether the player is currently inside a scenario.
    pub in_scenario: bool,
    /// Display name of the scenario (e.g. "Assault on Violet Hold").
    pub name: String,
    /// Scenario id as reported by the server.
    pub scenario_id: i32,
    /// Current active step index (1-based).
    pub current_step: i32,
    /// Total number of steps in the scenario.
    pub num_steps: i32,
    /// Scenario type flag (matches `Enum.ScenarioType` values).
    pub scenario_type: i32,
    /// Scenario flags used by the objective tracker.
    pub flags: i32,
    /// Experience reward supplied for the scenario.
    pub xp: i32,
    /// Money reward supplied for the scenario.
    pub money: i32,
    /// UI texture kit name for the scenario tracker background.
    pub texture_kit: String,
    /// Whether this is a tiered entrance scenario. Drives
    /// `C_ScenarioInfo.IsTieredEntranceScenario`.
    pub is_tiered_entrance: bool,
    /// Active challenge spells of a tiered entrance scenario. Drives
    /// `C_ScenarioInfo.GetTieredEntranceActiveSpells`.
    pub tiered_entrance_active_spells: Vec<i32>,
    /// Scenario theme color (r, g, b); None means the scenario has no
    /// display info. Drives `C_ScenarioInfo.GetDisplayInfo`.
    pub display_theme_color: Option<(f64, f64, f64)>,
    /// Ordered list of steps. Indexed by `step_id - 1`.
    pub steps: Vec<ScenarioStep>,
    /// Supplied per-token Enemy Forces credit; absent rows have no result.
    pub unit_criteria: HashMap<String, crate::c_api::c_scenario_info::UnitCriteriaProgress>,
}

/// Host-supplied presentation for the current scenario.
#[derive(Debug, Clone, Default)]
pub struct ScenarioPresentation {
    pub proving_grounds: Option<ProvingGroundsWave>,
    /// Pairs of (replacement step, superseded step).
    pub superseded_objectives: Vec<(i32, i32)>,
    /// `None` is a scenario without an area record.
    pub area_name: Option<String>,
    /// The step that a bonus step belongs to; an absent step applies to all steps.
    pub related_steps: std::collections::BTreeMap<i32, i32>,
    /// The server entry of a bonus step: whether the tracker shows its objective.
    pub shown_bonus_steps: std::collections::BTreeMap<i32, bool>,
    pub step_spells: std::collections::BTreeMap<i32, Vec<u32>>,
    pub map_pois: std::collections::BTreeMap<i32, ScenarioMapPois>,
}

#[derive(Debug, Clone, Default)]
pub struct ScenarioMapPois {
    pub icons: Vec<ScenarioMapIcon>,
    pub polygons: Vec<Vec<(f32, f32)>>,
}

#[derive(Debug, Clone)]
pub struct ScenarioMapIcon {
    pub x: f64,
    pub y: f64,
    pub atlas: String,
    pub description: String,
}

#[derive(Debug, Clone, Copy)]
pub struct ProvingGroundsWave {
    pub medal_index: i32,
    pub current_wave: i32,
    pub max_wave: i32,
    pub duration_seconds: f64,
}

impl ScenarioPresentation {
    /// The spells of the current step; none outside a scenario.
    pub fn current_spells(&self, scenario: &ScenarioState) -> &[u32] {
        let step = scenario.active_step();
        step.and_then(|step| self.step_spells.get(&step.step_id))
            .map_or(&[], Vec::as_slice)
    }
}

impl ScenarioState {
    /// The record of the current step; `None` outside a scenario.
    pub fn active_step(&self) -> Option<&ScenarioStep> {
        let current = self.in_scenario.then_some(self.current_step)?;
        self.step(current)
    }

    pub fn step(&self, step_id: i32) -> Option<&ScenarioStep> {
        self.steps.iter().find(|step| step.step_id == step_id)
    }

    /// The stages in their order: the steps but the bonus steps, by step ID.
    pub fn stage_ids(&self) -> Vec<i32> {
        let stages = self.steps.iter().filter(|step| !step.is_bonus_step);
        let mut ids: Vec<i32> = stages.map(|step| step.step_id).collect();
        ids.sort_unstable();
        ids
    }

    /// The order of the step plus 1, or 0 without its record. INFERRED: the step IDs give the
    /// order.
    pub fn stage_of(&self, step_id: i32) -> i32 {
        let order = self.stage_ids().into_iter().position(|id| id == step_id);
        order.map_or(0, |order| order as i32 + 1)
    }

    /// The stage of the stored step, also in a complete scenario.
    pub fn current_stage(&self) -> i32 {
        if self.in_scenario {
            self.stage_of(self.current_step)
        } else {
            0
        }
    }

    /// INFERRED: a scenario is complete when all its stages are. Bonus steps do not count.
    pub fn is_complete(&self) -> bool {
        let mut stages = self
            .steps
            .iter()
            .filter(|step| !step.is_bonus_step)
            .peekable();
        stages.peek().is_some() && stages.all(|step| step.completed)
    }

    /// The number of stages, 0 in a complete scenario.
    pub fn open_stages(&self) -> i32 {
        if self.is_complete() {
            0
        } else {
            self.num_steps
        }
    }
}

impl Default for ScenarioState {
    fn default() -> Self {
        Self {
            in_scenario: false,
            name: String::new(),
            scenario_id: 0,
            current_step: 1,
            num_steps: 0,
            scenario_type: 0,
            flags: 0,
            xp: 0,
            money: 0,
            texture_kit: String::new(),
            is_tiered_entrance: false,
            tiered_entrance_active_spells: Vec::new(),
            display_theme_color: None,
            steps: Vec::new(),
            unit_criteria: HashMap::new(),
        }
    }
}

/// One killing-blow entry within a death recap event. Drives
/// `C_DeathRecap.GetKillingBlows`. The spell_id / ability_name /
/// caster_name / amount fields mirror the retail multiret documented
/// on Wowhead/WoWDB.
#[derive(Debug, Clone)]
pub struct KillingBlowInfo {
    /// Spell or ability ID responsible for the killing blow.
    pub spell_id: u32,
    /// Display name of the spell/ability (may be empty if unknown).
    pub ability_name: String,
    /// Name of the caster that delivered the blow.
    pub caster_name: String,
    /// Raw damage or healing amount for the killing hit.
    pub amount: i64,
    /// True when the hit was an overkill (damage > remaining health).
    pub is_overkill: bool,
}

/// One host-supplied death recap event.
#[derive(Debug, Clone)]
pub struct DeathRecapEventInfo {
    pub current_hp: u64,
    pub amount: Option<i64>,
    pub timestamp: Option<f64>,
    pub source_guid: Option<String>,
}

/// One death event on the `SimState.death_recaps` list. Each entry
/// represents a single death and carries zero or more killing blows.
/// Drives `C_DeathRecap.GetKillingBlows` (blows for the most recent
/// entry) and `C_DeathRecap.GetMostRecentDeathRecap`.
#[derive(Debug, Clone)]
pub struct DeathRecapEntry {
    /// Internal recap id — mirrors the `recapID` concept used by
    /// `C_DeathRecap.GetRecapEvents`; 1-based.
    pub recap_id: u32,
    /// Whether the host marks this recap eligible for the default lookup.
    pub default_eligible: bool,
    /// Host-supplied events in recap order.
    pub events: Vec<DeathRecapEventInfo>,
    /// Host snapshot of maximum health at death, not current player health.
    pub max_health: u64,
    /// Zone / encounter name where the player died (informational).
    pub zone_name: String,
    /// Killing blows list (ordered from most damaging to least).
    pub killing_blows: Vec<KillingBlowInfo>,
}
