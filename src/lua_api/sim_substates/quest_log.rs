//! Quest-log state for `C_QuestLog.*` probes.
//!
//! The `quest_log: Vec<u32>` in `SimState` is the lightweight
//! accept/abandon list used by `quest_verbs.rs`; `QuestLogState` carries
//! the rich metadata surfaced to the 17 ported probe methods.

use super::GossipQuestRow;
use crate::c_api::quest_objectives::QuestObjectiveProgress;
use std::collections::{HashMap, HashSet};
use std::num::TryFromIntError;

#[cfg(any(feature = "client-wrath", modern_retail_api))]
const DAILY_QUEST_LIMIT: usize = 25;
#[cfg(feature = "client-wrath")]
mod wrath_rows;
#[cfg(feature = "client-wrath")]
mod wrath_seed;
#[cfg(feature = "client-wrath")]
pub use wrath_rows::WrathQuestRow;
#[cfg(feature = "client-wrath")]
pub(crate) use wrath_rows::WrathRow;

/// Rich quest-log entry used by `C_QuestLog.*` probes.
#[derive(Debug, Clone)]
pub struct QuestLogEntry {
    pub quest_id: i32,
    pub title: String,
    pub level: i32,
    /// Supplied legacy quest-log group recommendation; absence means no group.
    pub suggested_group_size: Option<u32>,
    pub is_complete: bool,
    pub is_failed: bool,
    pub is_meta: bool,
    /// Supplied account-wide classification, if known.
    pub is_account_quest: Option<bool>,
    /// Supplied faction restriction mask used by `GetQuestFactionGroup`.
    pub faction_mask: Option<i32>,
    pub is_world_quest: bool,
    /// R88e.2 explicit flags on this row; independent of world-quest status.
    pub info_flags: crate::c_api::c_quest_log::QuestInfoEntryFlags,
    pub is_replayable: bool,
    pub is_flagged_completed: bool,
    pub map_id: Option<i32>,
    /// Normalised map x/y (0.0–1.0).
    pub waypoint: Option<(f64, f64)>,
    /// `tagID` value for `GetQuestTagInfo`.
    pub tag_id: Option<i32>,
    /// Theme key returned by `GetQuestDetailsTheme`.
    pub details_theme: Option<String>,
    /// Optional spell objective shown in `QuestInfo_ShowSpecialObjectives`.
    pub criteria_spell_id: Option<i32>,
    pub criteria_spell_name: Option<String>,
    pub criteria_spell_texture: Option<String>,
    pub criteria_spell_finished: bool,
    /// Item rewards iterated by `GetNumQuestLogRewards` /
    /// `GetQuestLogRewardInfo`. Empty for quests with no item rewards.
    pub reward_items: Vec<QuestRewardItem>,
    /// Supplied dialog reward choices; empty means no choices.
    pub reward_choices: Vec<QuestRewardItem>,
    /// Supplied Wrath rewards; absent spell and zero points mean no reward.
    pub reward_spell: Option<QuestRewardSpell>,
    pub reward_arena_points: u32,
    pub reward_talents: u32,
    /// Resolved faction ID and amount, in the units consumed by FrameXML.
    pub reward_factions: Vec<(i32, i32)>,
    /// Currency rewards returned by
    /// `C_QuestLog.GetQuestRewardCurrencies`. Empty for quests with no
    /// currency rewards.
    pub currency_rewards: Vec<QuestRewardCurrency>,
    #[cfg(feature = "client-wrath")]
    pub wrath: WrathQuestRow,
}

/// One item-shaped reward entry surfaced by `GetQuestLogRewardInfo`.
/// `quality` is the `Enum.ItemQuality` ordinal (0=Poor … 7=Heirloom).
#[derive(Debug, Clone)]
pub struct QuestRewardItem {
    pub name: String,
    pub texture: String,
    pub count: i32,
    pub quality: i32,
    pub is_usable: bool,
    /// Supplied reward item ID; absent when the scenario does not name one.
    pub item_id: Option<u32>,
}

/// Spell presentation returned to the original Wrath reward consumer.
#[derive(Debug, Clone)]
pub struct QuestRewardSpell {
    pub spell_id: u32,
    pub texture: String,
    pub name: String,
    pub is_trade_skill: bool,
    pub is_learned: bool,
}

/// One currency-reward entry surfaced by
/// `C_QuestLog.GetQuestRewardCurrencies`. `texture` is a Blizzard-style
/// `Interface\Icons\…` path; the dialog passes it through `SetTexture`.
/// `base_reward_amount` is the pre-bonus value retail surfaces only
/// when known — `None` means "no base/bonus distinction for this
/// currency".
#[derive(Debug, Clone)]
pub struct QuestRewardCurrency {
    pub currency_id: i32,
    pub name: String,
    pub texture: String,
    pub total_reward_amount: i32,
    pub base_reward_amount: Option<i32>,
}

/// Reward values of one quest besides its item and currency rows.
#[derive(Debug, Clone, Default)]
pub struct QuestRewardValues {
    pub money: u32,
    /// Total and base XP.
    pub xp: (u32, u32),
    pub title: Option<String>,
    /// Completion text of the reward panel.
    pub text: String,
}

/// Supplied bounty presentation for one bounty-set member.
#[derive(Debug, Clone)]
pub struct QuestBounty {
    pub quest_id: i32,
    pub faction_id: i32,
    pub icon: Option<i32>,
    pub num_objectives: i32,
    pub turnin_requirement_text: Option<String>,
}

/// Backing state for `C_QuestLog.*` probes.
#[derive(Debug, Clone, Default)]
pub struct QuestLogState {
    pub(crate) map_observations: crate::c_api::quest_map_observations::QuestMapSnapshot,
    pub(crate) world_quest_watches: Vec<(i32, crate::c_api::QuestWatchType)>,
    /// Host-observed squared distance as published and same-continent flag.
    pub quest_distances: HashMap<i32, (u32, bool)>,
    /// Known task rewards that the host makes available on preload.
    pub pending_task_rewards: HashSet<i32>,
    /// Currency choices keyed by quest ID and one-based combined choice index.
    pub currency_reward_choices: HashMap<(i32, u32), QuestRewardCurrency>,
    /// Quest-log required currencies keyed by quest ID and one-based required index.
    pub required_currencies: HashMap<(i32, u32), QuestRewardCurrency>,
    #[cfg(feature = "client-wowforever")]
    pub(crate) quest_favor: crate::c_api::c_quest_info_system::QuestFavorState,
    /// Supplied reward money, XP, title and completion text by quest ID.
    pub(crate) reward_values: HashMap<i32, QuestRewardValues>,
    pub(crate) campaign_headers: crate::c_api::c_quest_log::campaign_headers::CampaignHeaders,
    /// Supplied quest-to-campaign associations, including completed quests.
    pub campaign_ids: HashMap<i32, i32>,
    /// Supplied chapter IDs in campaign order.
    pub campaign_chapter_ids: HashMap<i32, Vec<i32>>,
    pub campaign_chapters: HashMap<i32, crate::c_api::c_campaign_info::CampaignChapterInfo>,
    pub current_campaign_chapters: HashMap<i32, i32>,
    pub campaign_failures: HashMap<i32, crate::c_api::c_campaign_info::CampaignFailureReason>,
    pub entries: Vec<QuestLogEntry>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) offer_classifications:
        HashMap<i32, crate::c_api::c_quest_log::offer_classification::QuestOfferClassification>,
    /// Supplied quests that the server launched itself; a decline closes them at once.
    #[cfg(not(feature = "client-wrath"))]
    pub(crate) auto_launched: std::collections::HashSet<i32>,
    /// Supplied catalog records for map tasks, including tasks outside the log.
    pub(crate) map_tasks: Option<Vec<QuestLogEntry>>,
    /// Supplied cache details independent of active log membership.
    pub(crate) quest_descriptions: HashMap<i32, String>,
    /// Supplied objective narrative, independent of leaderboard progress rows.
    pub objective_narratives: HashMap<i32, String>,
    pub portrait_givers: HashMap<i32, crate::c_api::c_quest_log::portrait::QuestLogPortrait>,
    /// Supplied quest-owned item IDs destroyed when abandoning the quest.
    pub abandon_items: HashMap<i32, Vec<u32>>,
    /// Host-supplied quest-group capability; unset remains false (INFERRED, R88g8).
    pub group_creation_by_quest: HashMap<i32, bool>,
    pub activity_by_quest: HashMap<i32, u32>,
    /// Host-observed calling membership; independent of ordinary world quests.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub calling_quest_ids: HashSet<i32>,
    /// Supplied covenant calling-service availability, independent of quest membership.
    pub callings_unlocked: bool,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) calling_rows: Vec<crate::c_api::c_quest_log::callings::Calling>,
    /// Explicitly supplied countdowns displayed by the quest timer.
    #[cfg(any(
        feature = "client-wowforever",
        feature = "client-wrath",
        classic_client_api
    ))]
    pub timers: Vec<crate::c_api::c_quest_log::quest_timer::QuestTimer>,
    /// Wrath quest-log zone headers that the player collapsed.
    #[cfg(feature = "client-wrath")]
    pub(crate) collapsed_zones: std::collections::BTreeSet<String>,
    #[cfg(feature = "client-wowforever")]
    pub(crate) share_flags: HashMap<i32, u32>,
    #[cfg(feature = "retail-12-1-5")]
    pub(crate) pushable_quest_ids: HashSet<i32>,
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    ))]
    pub(crate) last_share_request: Option<i32>,
    /// R88e.2 quest-record autocomplete flags, independent of active log rows.
    pub info_record_autocomplete: HashMap<i32, bool>,
    /// Results of separate native category and list lookups, not log flags.
    pub task_category_five: HashSet<i32>,
    pub task_record_values: HashMap<i32, u8>,
    pub task_list_lookup_matches: HashSet<i32>,
    pub bounty_category_matches: HashSet<i32>,
    /// Supplied ready records outside the current quest log.
    pub abandon_ready_ids: HashSet<i32>,
    /// Supplied quest-record flags for abandonability and the PvP offer predicate.
    pub abandon_record_flags: HashMap<i32, u32>,
    /// Supplied classification flags for ready quest records.
    pub abandon_classification_flags: HashMap<i32, u32>,
    /// Supplied result of the unknown flag-2048 condition.
    pub abandon_conditional_blocked: HashMap<i32, bool>,
    /// Supplied native-style flags for entries in the current quest log.
    pub threat_entry_flags: HashMap<i32, u16>,
    /// Supplied bounties keyed by the existing bounty-set membership model.
    pub bounties_by_set: HashMap<i32, Vec<QuestBounty>>,
    /// Supplied active quest IDs keyed by represented party-member GUID.
    pub party_quest_ids: HashMap<String, HashSet<i32>>,
    /// Non-native host-supplied party-progress snapshots; empty until supplied by the host.
    pub party_progress:
        HashMap<i32, crate::c_api::quest_party_progress::QuestPartyProgressSnapshot>,
    /// Host inputs for quest-ID request context, quest-cache fields and the
    /// selected inventory object. Native writer routes are not inferred.
    pub quest_special_item_inputs: crate::c_api::quest_special_item::QuestSpecialItemInputs,
    pub additional_highlights: HashMap<i32, crate::c_api::c_quest_log::QuestAdditionalHighlights>,
    /// Watched quests in the order of `AddQuestWatch`. Wrath (build 12340) keeps an
    /// ID until log refresh; Mists, Era and Anniversary drop it with the quest.
    #[cfg(any(feature = "client-wrath", classic_client_api))]
    pub manual_watch_ids: Vec<i32>,
    /// The player collapsed the zone header of the Mists, Era or Anniversary log.
    pub(crate) quests_collapsed: bool,
    pub objective_progress: HashMap<i32, QuestObjectiveProgress>,
    /// Explicit map pin item-drop tooltip rows, keyed by active quest ID.
    pub item_drop_tooltips: HashMap<i32, Vec<crate::c_api::quest_objectives::QuestObjective>>,
    /// Explicit turn-in requirements, keyed by active quest ID.
    pub progress_requirements:
        HashMap<i32, crate::c_api::quest_objectives::QuestProgressRequirements>,
    /// Explicit quest-dialog materials; absence leaves the original UI default.
    pub background_materials: HashMap<i32, String>,
    pub readiness: crate::c_api::quest_readiness::QuestReadinessState,
    pub offer: crate::c_api::c_quest_offer::QuestOfferState,
    /// Shared prepared output: readers do not implicitly refresh on selection.
    pub processed_reward_factions: Vec<(i32, i32)>,
    /// Player daily fields, separate from active rows and completion history.
    #[cfg(any(feature = "client-wrath", modern_retail_api))]
    pub daily_quest_ids: [u32; DAILY_QUEST_LIMIT],
    /// Quest IDs already turned in / permanently completed.
    /// Drives `GetAllCompletedQuestIDs` and `IsQuestFlaggedCompleted`.
    pub completed_quest_ids: HashSet<i32>,
    /// Simulator acceptance receipt, not native inventory acquisition.
    pub turn_in_choices: HashMap<i32, usize>,
}

impl QuestLogState {
    /// Refresh-time cleanup, deliberately not part of the abandon response.
    #[cfg(feature = "client-wrath")]
    pub fn prune_manual_watches(&mut self) {
        let entries = &self.entries;
        self.manual_watch_ids
            .retain(|id| entries.iter().any(|entry| entry.quest_id == *id));
    }

    pub fn process_reward_factions(&mut self, quest_id: Option<u32>) {
        self.processed_reward_factions = self
            .entries
            .iter()
            .find(|entry| Some(entry.quest_id as u32) == quest_id)
            .map(|entry| entry.reward_factions.clone())
            .unwrap_or_default();
    }

    /// Remove active membership and auxiliary state without completing the quest.
    pub fn abandon(&mut self, quest_id: i32) -> bool {
        let before = self.entries.len();
        self.entries.retain(|entry| entry.quest_id != quest_id);
        if self.entries.len() == before {
            return false;
        }
        self.objective_progress.remove(&quest_id);
        self.item_drop_tooltips.remove(&quest_id);
        self.progress_requirements.remove(&quest_id);
        self.background_materials.remove(&quest_id);
        self.readiness.remove_quest(quest_id);
        self.offer.major_faction_rewards.remove(&quest_id);
        self.remove_classic_watch(quest_id);
        true
    }

    fn remove_classic_watch(&mut self, _quest_id: i32) {
        #[cfg(classic_client_api)]
        self.manual_watch_ids.retain(|id| *id != _quest_id);
    }

    /// Authored simulator transition, not native validation/reward behavior.
    /// History alone does not block a represented completed row (including seeds).
    pub fn turn_in(&mut self, quest_id: i32) -> bool {
        let eligible = quest_id > 0
            && self
                .entries
                .iter()
                .any(|entry| entry.quest_id == quest_id && entry.is_complete && !entry.is_failed);
        if !eligible {
            return false;
        }
        self.entries.retain(|entry| entry.quest_id != quest_id);
        self.objective_progress.remove(&quest_id);
        self.item_drop_tooltips.remove(&quest_id);
        self.progress_requirements.remove(&quest_id);
        self.background_materials.remove(&quest_id);
        self.readiness.remove_quest(quest_id);
        self.offer.major_faction_rewards.remove(&quest_id);
        self.completed_quest_ids.insert(quest_id);
        self.remove_classic_watch(quest_id);
        true
    }

    /// Snapshot the selected offer, retaining known metadata for this exact quest.
    /// Unknown ordinary offers use authored simulator policy, not native defaults.
    pub fn snapshot_gossip_offer(
        &self,
        offer: &GossipQuestRow,
    ) -> Result<QuestLogEntry, TryFromIntError> {
        let quest_id = i32::try_from(offer.quest_id)?;
        let mut snapshot = self
            .entries
            .iter()
            .find(|entry| entry.quest_id == quest_id)
            .cloned()
            .unwrap_or_else(|| ordinary_offer_entry(quest_id, offer));
        snapshot.title = offer.title.clone();
        snapshot.level = offer.quest_level;
        snapshot.is_complete = offer.is_complete == Some(true);
        snapshot.is_meta = offer.is_meta;
        snapshot.is_flagged_completed =
            snapshot.is_flagged_completed || self.completed_quest_ids.contains(&quest_id);
        Ok(snapshot)
    }

    pub fn seeded() -> Self {
        if cfg!(feature = "client-wowforever") {
            return Self {
                entries: forever_quest_rows(),
                quest_descriptions: seeded_descriptions(),
                objective_progress: crate::c_api::quest_objectives::seeded_progress(),
                ..Self::default()
            };
        }
        let mut entries = vec![lost_expedition_entry(), defending_the_gates_entry()];
        if crate::client_profile::ACTIVE.ships_world_quests() {
            entries.extend([glittering_geodes_entry(), earthen_relic_recovery_entry()]);
        }
        #[cfg(feature = "client-wrath")]
        let entries = wrath_seed::with_wrath_attributes(entries);
        Self {
            entries,
            #[cfg(feature = "client-wrath")]
            reward_values: wrath_seed::reward_values(),
            // Simulator policy: the character watches the quests it starts with.
            #[cfg(classic_client_api)]
            manual_watch_ids: vec![80_000, 80_001],
            quest_descriptions: seeded_descriptions(),
            objective_progress: crate::c_api::quest_objectives::seeded_progress(),
            objective_narratives: seeded_objective_narratives(),
            completed_quest_ids: seeded_completed_quest_ids(),
            ..Self::default()
        }
    }
}

fn seeded_objective_narratives() -> HashMap<i32, String> {
    // INFERRED (R88h109): Retail scenario narrative uses the authored quest
    // description's objective sentence, not the progress counter labels.
    if !cfg!(feature = "retail-12-1-5") {
        return HashMap::new();
    }
    [
        (
            80000,
            "Collect what remains and piece together what happened.",
        ),
        (
            80001,
            "Lend your strength to the defense until reinforcements arrive from Goldshire.",
        ),
    ]
    .into_iter()
    .map(|(id, text)| (id, text.into()))
    .collect()
}

fn seeded_descriptions() -> HashMap<i32, String> {
    use crate::lua_api::globals::quest_surface::data::AUTHORED_QUESTS;
    AUTHORED_QUESTS
        .iter()
        .map(|quest| (quest.quest_id, quest.description.into()))
        .collect()
}

fn forever_quest_rows() -> Vec<QuestLogEntry> {
    use crate::lua_api::globals::quest_surface::data::AUTHORED_QUESTS;
    AUTHORED_QUESTS
        .iter()
        .map(|quest| QuestLogEntry {
            quest_id: quest.quest_id,
            title: quest.title.into(),
            level: if quest.quest_id == 12 { 12 } else { 15 },
            map_id: Some(1436),
            ..seed_quest_defaults()
        })
        .collect()
}

/// Explicit initial state for simulator-authored ordinary gossip offers.
/// POI polygons supply a map, never a quest-giver waypoint; other unsupported
/// metadata stays absent and this scenario has no item/currency rewards.
fn ordinary_offer_entry(quest_id: i32, offer: &GossipQuestRow) -> QuestLogEntry {
    QuestLogEntry {
        quest_id,
        title: offer.title.clone(),
        level: offer.quest_level,
        suggested_group_size: None,
        is_complete: offer.is_complete == Some(true),
        is_failed: false,
        is_meta: offer.is_meta,
        is_account_quest: None,
        faction_mask: None,
        is_world_quest: false,
        info_flags: Default::default(),
        is_replayable: false,
        is_flagged_completed: false,
        map_id: crate::quest_poi_blobs::get_quest_blobs(offer.quest_id)
            .first()
            .map(|blob| blob.map_id as i32),
        waypoint: None,
        tag_id: None,
        details_theme: None,
        criteria_spell_id: None,
        criteria_spell_name: None,
        criteria_spell_texture: None,
        criteria_spell_finished: false,
        reward_items: Vec::new(),
        reward_choices: Vec::new(),
        reward_spell: None,
        reward_arena_points: 0,
        reward_talents: 0,
        reward_factions: Vec::new(),
        currency_rewards: Vec::new(),
        #[cfg(feature = "client-wrath")]
        wrath: Default::default(),
    }
}

/// Shared field defaults for seeded entries: level 80 or the level cap of the
/// client, default player map, tag 0, all bool flags false, no waypoint / details theme.
/// Per-quest builders override the distinctive fields via struct-update
/// syntax.
fn seed_quest_defaults() -> QuestLogEntry {
    QuestLogEntry {
        quest_id: 0,
        title: String::new(),
        level: crate::client_profile::capped_character_level(80),
        suggested_group_size: None,
        is_complete: false,
        is_failed: false,
        is_meta: false,
        is_account_quest: None,
        faction_mask: None,
        is_world_quest: false,
        info_flags: Default::default(),
        is_replayable: false,
        is_flagged_completed: false,
        map_id: Some(crate::c_api::c_map::DEFAULT_PLAYER_MAP_ID),
        waypoint: None,
        tag_id: Some(0),
        details_theme: None,
        criteria_spell_id: None,
        criteria_spell_name: None,
        criteria_spell_texture: None,
        criteria_spell_finished: false,
        reward_items: Vec::new(),
        reward_choices: Vec::new(),
        reward_spell: None,
        reward_arena_points: 0,
        reward_talents: 0,
        reward_factions: Vec::new(),
        currency_rewards: Vec::new(),
        #[cfg(feature = "client-wrath")]
        wrath: Default::default(),
    }
}

impl QuestLogEntry {
    /// Construct an ordinary host-supplied quest row.
    pub fn new_supplied(quest_id: i32, title: String, is_complete: bool) -> Self {
        Self {
            quest_id,
            title,
            is_complete,
            ..seed_quest_defaults()
        }
    }

    /// The `"reward"` or `"choice"` row at a one-based index. The counts, getters,
    /// links and tooltips of a quest select their rows here.
    pub fn reward_row(&self, selector: &str, index: usize) -> Option<&QuestRewardItem> {
        let rows = match selector {
            "reward" => &self.reward_items,
            "choice" => &self.reward_choices,
            _ => return None,
        };
        rows.get(index.checked_sub(1)?)
    }
}

fn lost_expedition_entry() -> QuestLogEntry {
    QuestLogEntry {
        quest_id: 80000,
        title: "The Lost Expedition".into(),
        waypoint: Some((0.45, 0.35)),
        ..seed_quest_defaults()
    }
}

fn defending_the_gates_entry() -> QuestLogEntry {
    QuestLogEntry {
        quest_id: 80001,
        title: "Defending the Gates".into(),
        is_complete: true,
        ..seed_quest_defaults()
    }
}

fn earthen_relic_recovery_entry() -> QuestLogEntry {
    QuestLogEntry {
        quest_id: 90101,
        title: "Earthen Relic Recovery".into(),
        is_world_quest: true,
        info_flags: crate::c_api::c_quest_log::QuestInfoEntryFlags {
            is_task: true,
            is_bounty: false,
        },
        is_replayable: true,
        waypoint: Some((0.62, 0.58)),
        tag_id: Some(2),
        ..seed_quest_defaults()
    }
}

fn glittering_geodes_entry() -> QuestLogEntry {
    QuestLogEntry {
        quest_id: 90001,
        title: "Glittering Geodes".into(),
        is_world_quest: true,
        info_flags: crate::c_api::c_quest_log::QuestInfoEntryFlags {
            is_task: true,
            is_bounty: false,
        },
        is_replayable: true,
        map_id: Some(2025),
        waypoint: Some((0.52, 0.63)),
        tag_id: Some(2),
        ..seed_quest_defaults()
    }
}

fn seeded_completed_quest_ids() -> HashSet<i32> {
    HashSet::from([79999, 80001])
}
