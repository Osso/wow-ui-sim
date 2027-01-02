//! Collection / inventory / world-object data types.

pub use super::auction_house::AuctionBrowseResult;
pub use super::auction_house::AuctionReplicateItem;
pub use super::auction_house::AuctionRowInfo;
pub use super::auction_house::AuctionSellQuote;
pub use super::auction_house::BidAuction;
pub use super::auction_house::BrowseQuery;
pub use super::auction_house::CommodityPurchaseQuote;
pub use super::auction_house::CommoditySearchResults;
pub use super::auction_house::ItemSearchKey;
pub use super::auction_house::ItemSearchResults;
pub use super::auction_house::LegacyAuctionState;
pub use super::auction_house::OwnedAuction;
use super::letter_stationery::{GM_STATIONERY, LetterStationery, letter_stationery};
pub use sim_inventory::{AppliedTransmog, BagItem};

/// A Great Vault activity slot (one row/tier in the weekly rewards UI).
#[derive(Debug, Clone)]
pub struct GreatVaultActivity {
    /// WeeklyRewardChestThresholdType: 1=Activities, 2=RankedPvP, 3=Raid, 6=World.
    pub activity_type: i32,
    /// Supplied WeeklyRewardChestThreshold record ID (zero if not supplied).
    pub id: u32,
    /// Supplied WeeklyRewardChestActivityTier record ID (zero if not supplied).
    pub activity_tier_id: u32,
    /// Slot index within the row (1-3).
    pub index: i32,
    /// Number of activities required to unlock this slot.
    pub threshold: i32,
    /// Current progress toward the threshold.
    pub progress: i32,
    /// Key level, boss difficulty, or rating.
    pub level: i32,
    /// Supplied season-specific raid threshold format, if present.
    pub raid_string: Option<String>,
    /// Supplied reward choices associated with this activity.
    pub rewards: Vec<GreatVaultActivityReward>,
}

/// WeeklyRewardActivityRewardInfo (Retail WeeklyRewardsDocumentation.lua:328).
#[derive(Debug, Clone)]
pub struct GreatVaultActivityReward {
    pub reward_type: i32,
    pub id: i32,
    pub quantity: i32,
    pub item_db_id: Option<u64>,
}

/// Inputs from the selected mount-link route, not the preview display list.
#[derive(Debug, Default, Clone)]
pub struct MountLinkSelection {
    pub creature_display_id: u32,
    pub replacement: u32,
    pub customization_text: String,
}

/// A supplied MountXDisplay row. None means that the condition field is unknown.
#[derive(Debug, Clone, Copy)]
pub struct MountDisplayRow {
    pub display_id: u32,
    pub condition_id: Option<u32>,
}

/// Resolved player customization data for a primary creature display.
#[derive(Debug, Default, Clone)]
pub struct MountLinkAppearance {
    pub replacement_display_id: u32,
    pub customization_text: String,
}

/// Supplied inputs at the Retail link selector's condition/model lookup boundaries.
#[derive(Debug, Default, Clone)]
pub struct RetailMountLinkInputs {
    pub display_mask: u8,
    pub passing_conditions: std::collections::HashSet<u32>,
    pub model_match_counts: std::collections::HashMap<u32, usize>,
    pub appearances: std::collections::HashMap<u32, MountLinkAppearance>,
}

/// A mount in the mount journal.
#[derive(Debug, Clone)]
pub struct MountData {
    pub mount_id: u32,
    pub name: String,
    pub spell_id: u32,
    pub icon: u32,
    pub is_collected: bool,
    pub is_usable: bool,
    pub mount_type: u32,
    pub filter_type: i32,
    pub source_type: i32,
    pub source_text: String,
    /// Supplied Mount lore (detail-pane result 2); empty without catalog text.
    pub lore_text: String,
    pub link_selection: Option<MountLinkSelection>,
    /// The faction that can use the mount, as `PlayerState::faction` names it; none for both.
    pub faction: Option<&'static str>,
    /// The supplied result of the player condition of the mount; none for condition 0.
    pub player_condition: Option<bool>,
}

/// A battle pet in the pet journal.
#[derive(Debug, Clone)]
pub struct PetData {
    pub pet_id: String,
    pub species_id: u32,
    pub name: String,
    pub icon: u32,
    /// Zero-based BattlePetSpecies type enum.
    pub pet_type: i32,
    /// Supplied one-based journal source index, when known.
    pub source_index: Option<i32>,
    pub level: i32,
    pub quality: i32,
    pub is_collected: bool,
    /// Player-assigned name; `None` shows the species name.
    pub custom_name: Option<String>,
    pub is_favorite: bool,
    /// Supplied release eligibility, not a species-derived restriction.
    pub release_allowed: bool,
    /// Supplied primary species flag word; None retains existing scenario metadata.
    pub journal_species_flags: Option<u32>,
    /// Supplied instance-only restrictions and separate species lookup key.
    pub journal_owned_flags: Option<PetJournalOwnedFlags>,
    /// Species may be assigned to housing decor (12.1.0 `canAttachToDecor`).
    pub can_attach_to_decor: bool,
    /// Species model scale (12.1.0 `creatureModelScale`); `None` when unset.
    pub creature_model_scale: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct PetJournalOwnedFlags {
    pub instance_flags: u32,
    pub secondary_species_id: Option<u32>,
}

impl PetData {
    /// This catalog uses the species key as its journal display ID projection.
    /// An owned record without a species key has no display data.
    pub fn journal_display_id(&self) -> Option<u32> {
        (self.species_id != 0).then_some(self.species_id)
    }

    /// INFERRED R88h75: DB2 BattlePetSpecies.PetTypeEnum is zero-based;
    /// PetJournal's public luaIndex and icon suffix table are one-based.
    pub fn pet_type_index(&self) -> i32 {
        self.pet_type + 1
    }
}

/// A toy in the toy box.
#[derive(Debug, Clone)]
pub struct ToyData {
    pub item_id: u32,
    pub name: String,
    pub icon: u32,
    pub is_collected: bool,
    pub is_usable: bool,
}

/// A campsite/warband-scene entry in the collections journal.
#[derive(Debug, Clone)]
pub struct WarbandSceneData {
    pub warband_scene_id: u32,
    pub name: String,
    pub description: String,
    pub source: String,
    pub quality: i32,
    pub texture_kit: String,
    pub is_collected: bool,
    pub is_favorite: bool,
    pub has_fanfare: bool,
    pub source_type: i32,
}

/// An heirloom item in the collection.
#[derive(Debug, Clone)]
pub struct HeirloomData {
    pub item_id: u32,
    pub name: String,
    /// Equipment location string (e.g. "INVTYPE_HEAD", "INVTYPE_SHOULDER").
    pub equip_loc: String,
    /// Icon fileDataID.
    pub icon: u32,
    /// Current upgrade level (0 = base, max varies by expansion).
    pub upgrade_level: i32,
    /// Source description (e.g. "Vendor", "Achievement").
    pub source: String,
    /// Minimum effective level.
    pub min_level: i32,
    /// Maximum effective level at current upgrade.
    pub max_level: i32,
}

/// One chat bubble visible in the world (NPC speech, emote, say, etc.).
/// Drives `C_ChatBubbles.GetAllChatBubbles`. Since we don't render 3D
/// world chat bubbles the frame_id is advisory only — callers get a
/// lightweight table per bubble rather than a real Frame.
#[derive(Debug, Clone)]
pub struct ChatBubble {
    /// The message text shown in the bubble.
    pub message: String,
    /// Name of the unit speaking (e.g. "Thrall").
    pub sender: String,
    /// Chat type string (e.g. "SAY", "YELL", "EMOTE").
    pub chat_type: String,
    /// Frame id of the owning frame when one exists.
    pub frame_id: Option<u64>,
}

/// Metadata for an LFG category (Dungeons, Raids, etc.). Drives
/// `C_LFGInfo.GetLFGCategoryInfo(categoryID)` and
/// `C_LFGList.GetLfgCategoryInfo(categoryID)`. Seeded with standard
/// retail categories: 2=Dungeons, 3=Raids, 4=Arenas, 6=Custom, 9=Battlegrounds.
#[derive(Debug, Clone)]
pub struct LfgCategoryInfo {
    /// Display name shown in the Group Finder tab.
    pub name: String,
    /// Text of the empty search box, or empty for the text of the stock UI.
    pub search_prompt: String,
    /// Sort order within the category picker.
    pub order: i32,
    /// Whether recommended groups are shown in a separate section.
    pub separate_recommended: bool,
    /// Whether to prefer activities in the player's current area.
    pub prefer_current_area: bool,
    /// Whether cross-faction groups are allowed.
    pub allow_cross_faction: bool,
    /// Whether to automatically select an activity when entering.
    pub auto_choose_activity: bool,
    /// Whether to show the playstyle dropdown.
    pub show_playstyle_dropdown: bool,
}

/// An activity group (sub-grouping within a category).
/// Drives `C_LFGList.GetAvailableActivityGroups` and `GetActivityGroupInfo`.
#[derive(Debug, Clone)]
pub struct LfgActivityGroupInfo {
    pub group_id: u32,
    pub name: String,
    pub order_index: i32,
}

/// `Enum.LFGListFilter` (`LFGConstantsDocumentation.lua` of each client that has it).
pub mod lfg_list_filter {
    pub const RECOMMENDED: u32 = 1;
    pub const NOT_RECOMMENDED: u32 = 2;
    pub const PVE: u32 = 4;
    pub const PVP: u32 = 8;
    pub const TIMERUNNING: u32 = 16;
    pub const CURRENT_EXPANSION: u32 = 32;
    pub const CURRENT_SEASON: u32 = 64;
    pub const NOT_CURRENT_SEASON: u32 = 128;
}

/// An individual activity within a group.
/// Drives `C_LFGList.GetAvailableActivities` and `GetActivityInfoTable`.
#[derive(Debug, Clone)]
pub struct LfgActivityInfo {
    pub activity_id: u32,
    pub group_id: u32,
    pub category_id: i32,
    pub full_name: String,
    pub short_name: String,
    pub min_level: i32,
    /// Level that opens the activity, or 0.
    pub required_level: i32,
    pub max_level_suggestion: i32,
    pub max_players: i32,
    pub item_level: i32,
    /// `lfg_list_filter` bits without the season and the expansion.
    pub filters: u32,
    /// Enum.LFGListDisplayType (0=ClassEnumerate, 1=ItemLevel, etc.).
    pub display_type: i32,
    pub order_index: i32,
    pub difficulty_id: i32,
    pub map_id: i32,
    pub allow_cross_faction: bool,
    /// Only for a Remix character.
    pub remix: bool,
    pub expansion: i32,
    /// Host-supplied current area and challenge-map association for listing selection.
    pub is_current_area: bool,
    pub challenge_map_id: Option<i32>,
}

/// A supplied queue entry for a legacy LFG category.
#[derive(Debug, Clone)]
pub struct LfgQueueEntry {
    pub category_id: i32,
    pub entry_id: i32,
    pub hide_name: bool,
    #[cfg(modern_retail_api)]
    pub premade_launch_count: Option<usize>,
}

/// A supplied LFD lock row consumed by the Group Finder frame.
#[derive(Debug, Clone)]
pub struct LfgLockState {
    pub lfg_id: i32,
    pub reason: i32,
    pub hide_entry: bool,
    /// What the reason text names, for example an item or a quest.
    pub sub_reasons: [i32; 2],
    /// A text of the server that replaces the text of the reason.
    pub text: Option<String>,
    /// The lock closes only this role.
    pub role_id: Option<i32>,
}

impl LfdDungeonInfo {
    /// `LfgType` of the client table.
    const INSTANCE_TYPE: i32 = 1;
    const RAID_TYPE: i32 = 2;

    /// `LFG_SUBTYPEID_*` of the stock UI.
    const DUNGEON: i32 = 1;
    const HEROIC: i32 = 2;
    const RAID: i32 = 3;

    pub fn admits_level(&self, level: i32) -> bool {
        (self.min_level..=self.max_level).contains(&level)
    }

    /// A dungeon queue that the player joins without a choice of the dungeon.
    pub fn is_random_dungeon(&self) -> bool {
        self.is_random && matches!(self.subtype_id, Self::DUNGEON | Self::HEROIC)
    }

    /// A row below a header of the dungeon list, or the header.
    pub fn is_listed_dungeon(&self) -> bool {
        self.group_id < 0 && self.type_id != Self::RAID_TYPE
    }

    /// A row of the Raid Browser of Wrath, or its header.
    pub fn is_listed_raid(&self) -> bool {
        self.group_id < 0 && self.type_id == Self::RAID_TYPE
    }

    /// A wing of the Raid Finder.
    pub fn is_raid_wing(&self) -> bool {
        self.type_id == Self::INSTANCE_TYPE && self.subtype_id == Self::RAID
    }

    /// By the group size, or by the `TypeID` of the client table where no size is known.
    /// Nothing for a zone or a battleground.
    pub fn is_raid(&self) -> Option<bool> {
        match (self.max_players, self.type_id) {
            (0, 1) => Some(false),
            (0, 2) => Some(true),
            (0, _) => None,
            (size, _) => Some(size > 5),
        }
    }
}

/// A dungeon entry for the LFD (Looking for Dungeon) panel.
/// Drives `GetLFGDungeonInfo`, `GetLFDChoiceOrder`, etc.
#[derive(Debug, Clone, Default)]
pub struct LfdDungeonInfo {
    /// Negative ids are header rows; positive ids are dungeons.
    pub dungeon_id: i32,
    pub name: String,
    /// 1=Dungeon, 2=HeroicDifficulty, 6=Random.
    pub type_id: i32,
    pub subtype_id: i32,
    pub min_level: i32,
    pub max_level: i32,
    pub rec_level: i32,
    pub min_rec_level: i32,
    pub max_rec_level: i32,
    pub expansion_level: i32,
    pub group_id: i32,
    pub texture_filename: String,
    /// File ID of the background, or 0.
    pub background_file_id: i32,
    /// File ID of the icon, or 0.
    pub icon_file_id: u32,
    pub map_id: u32,
    pub difficulty: i32,
    pub max_players: i32,
    pub description: String,
    pub is_holiday: bool,
    pub is_timewalker: bool,
    /// Display season of a season queue and its dungeons, or 0.
    pub season: i32,
    /// Only for a Remix character.
    pub remix: bool,
    /// Its event does not run, or the player joins it outside the finder.
    pub is_closed: bool,
    /// Exact group-size requirement for special queues. Values <= 1 represent
    /// normal Dungeon Finder entries that can fill missing roles.
    pub min_players: i32,
    pub map_name: String,
    pub min_gear: i32,
    pub is_scaling_dungeon: bool,
    /// Whether this entry shows in the random-dungeon dropdown.
    pub is_random: bool,
    /// Whether `C_LFGInfo.IsLFGFollowerDungeon` returns true.
    pub is_follower_dungeon: bool,
    /// Explicit simulator classification; no native Training Grounds IDs are seeded.
    pub training_ground_kind: Option<crate::c_api::c_pvp::TrainingGroundKind>,
}

#[derive(Debug, Clone)]
pub struct LfgRoleSelection {
    pub leader: bool,
    pub tank: bool,
    pub healer: bool,
    pub dps: bool,
}

impl Default for LfgRoleSelection {
    fn default() -> Self {
        Self {
            leader: false,
            tank: false,
            healer: false,
            dps: true,
        }
    }
}

pub use crate::c_api::c_area_poi_info::AreaPoiInfo;

/// Seeded achievement metadata keyed by achievement id in
/// `SimState.achievements`. Drives
/// `C_AchievementInfo.GetAchievementInfo`, `GetRewardItemID`, and
/// `IsValidAchievement`. Only the commonly-referenced few are
/// seeded; everything else returns `IsValidAchievement == false`.
///
/// `completed` / `was_earned_by_me` are derived from
/// `WorldState.earned_achievements` at read time, not stored on the
/// row, so `admin::mark_achievement_earned` flips the right bits
/// without having to touch this map.
#[derive(Debug, Clone)]
pub struct AchievementInfo {
    pub achievement_id: i32,
    pub name: String,
    pub points: i32,
    pub description: String,
    pub flags: i32,
    pub icon: i32,
    pub reward_text: String,
    pub is_guild: bool,
    pub is_statistic: bool,
    /// Item id rewarded when the achievement is earned; `None` when
    /// there is no item reward.
    pub reward_item_id: Option<i32>,
}

/// Snapshot of the comparison target's achievement progress, written
/// when `SetAchievementComparisonUnit` selects a friend/inspect target
/// and read by `GetAchievementComparisonInfo`,
/// `GetComparisonAchievementPoints`,
/// `GetComparisonCategoryNumAchievements`, and
/// `GetComparisonStatistic`. Empty by default — getters then return
/// "not earned" / 0 / nil so the comparison header desaturates and the
/// per-card friend column displays `INCOMPLETE`.
#[derive(Debug, Clone, Default)]
pub struct AchievementComparisonData {
    /// Achievement ids the comparison target has earned.
    pub earned: ::std::collections::HashSet<i32>,
    /// Per-achievement `(month, day, year)` completion timestamp the
    /// comparison frame renders via `FormatShortDate`.
    pub completion_dates: ::std::collections::HashMap<i32, (i32, i32, i32)>,
    /// Pre-formatted statistic display string per achievement id —
    /// powers `GetComparisonStatistic`.
    pub statistics: ::std::collections::HashMap<i32, String>,
}

/// Statistic display data keyed by achievement id in
/// `SimState.achievement_statistics`. Drives the legacy global
/// `GetStatistic(achievementID)`, which `AchievementFrameStats`
/// renders in the Summary statistic rows. Empty by default —
/// unseeded ids return `(nil, false)` and the tooltip's `"--"`
/// fallback kicks in client-side.
#[derive(Debug, Clone, Default)]
pub struct AchievementStatistic {
    /// Pre-formatted statistic display string (e.g. `"1234"` or
    /// `"1h 23m"`).
    pub quantity: String,
    /// True when the value is a numeric counter (vs. a derived
    /// time/string). Mirrors the second return of the legacy global.
    pub is_counter: bool,
}

/// Achievement search state in `SimState.achievement_search`. Drives
/// `SetAchievementSearchString` plus the four read-only getters
/// (`GetAchievementSearchProgress`, `GetAchievementSearchSize`,
/// `GetNumFilteredAchievements`, `GetFilteredAchievementID`) consumed
/// by `AchievementFrameSearchProgressBar_OnUpdate` and
/// `AchievementFrame_ShowSearchPreviewResults`. Default state is empty:
/// progress/size both 0 so the addon's `size > 0` guard short-circuits
/// the progress bar.
#[derive(Debug, Clone, Default)]
pub struct AchievementSearchState {
    /// Last query passed to `SetAchievementSearchString`.
    pub query: String,
    /// Server-side scan progress. Synchronous impl sets this equal to
    /// `size` so the progress bar fills immediately.
    pub progress: i32,
    /// Total work units the search needs to scan. Synchronous impl
    /// sets this to the result count.
    pub size: i32,
    /// Achievement ids matching the active query. Indexed 1..=N by
    /// `GetFilteredAchievementID(index)`.
    pub filtered_ids: Vec<i32>,
}

/// Reputation gating metadata keyed by achievement id in
/// `SimState.achievement_guild_rep`. Drives the legacy global
/// `GetAchievementGuildRep`, which the achievement tooltip calls to
/// decorate reputation-locked rows (e.g. Justicar) with the gating
/// faction's standing. The default `HashMap` is empty: ungated
/// achievements simply produce `(false, false, nil)`.
#[derive(Debug, Clone, Default)]
pub struct AchievementGuildRep {
    /// True when the achievement is gated behind a reputation level.
    pub requires_rep: bool,
    /// True when the player meets the gating threshold.
    pub has_rep: bool,
    /// Reputation level (`Standing` enum) required to unlock — `None`
    /// when `requires_rep == false`.
    pub rep_level: Option<i32>,
}

/// Per-map metadata keyed by ui-map id in `SimState.maps`. Drives
/// `GetMapChildrenInfo` and `GetPlayerMapPosition`. Only a handful of ids
/// commonly referenced by Blizzard UI and addons are seeded.
#[derive(Debug, Clone)]
pub struct MapData {
    pub ui_map_id: i32,
    pub name: String,
    /// `UIMapType` token (1=World, 2=Continent, 3=Zone, 4=Dungeon).
    pub map_type: i32,
    /// Parent map id in the hierarchy. `0` for the Cosmic root.
    pub parent_map_id: i32,
    /// `UIMapFlag` bitmask (0 = no flags).
    pub flags: i32,
    /// Direct children of this map in display order. Drives
    /// `GetMapChildrenInfo` (filtered by mapType when the caller
    /// passes one).
    pub child_map_ids: Vec<i32>,
    /// Normalized child rects in this map's coordinate space, used by
    /// `C_Map.GetMapInfoAtPosition` to resolve a point on this parent
    /// back to a leaf zone. Each rect's `(left, right, top, bottom)`
    /// uses Blizzard's UI convention where `top < bottom` (y grows
    /// downward, 0 = top edge). Empty for leaf maps.
    pub child_rects: Vec<MapChildRect>,
    /// Normalized rect describing where this map sits inside its
    /// `parent_map_id`'s coordinate space. `None` for root maps and
    /// for any map whose placement on its parent is not seeded.
    /// Drives `C_Map.GetMapRectOnMap`, which composes these rects up
    /// the parent chain to project the map onto a non-direct
    /// ancestor.
    pub rect_on_parent: Option<MapRect>,
    /// INFERRED (R88cy pending): supplied UI map group for floor navigation.
    pub map_group_id: Option<i32>,
    /// INFERRED (R88cy pending): ordering index within its UI map group.
    pub map_group_relative_height_index: i32,
    /// Supplied player minimum/maximum and pet minimum/maximum levels.
    pub levels: Option<[u32; 4]>,
}

/// One entry in `MapData.child_rects`. The child whose rect contains a
/// queried point is returned by `C_Map.GetMapInfoAtPosition`.
#[derive(Debug, Clone, Copy)]
pub struct MapChildRect {
    pub map_id: i32,
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

/// Normalized rect in some parent map's coordinate space. Used by
/// `MapData.rect_on_parent` to position a child within its direct
/// parent; `C_Map.GetMapRectOnMap` composes these up the chain.
/// Follows Blizzard's UI convention where `top < bottom` (y grows
/// downward, 0 = top edge).
#[derive(Debug, Clone, Copy)]
pub struct MapRect {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

/// Per-currency info keyed by currency id in `SimState.currency_info`.
/// Drives `C_CurrencyInfo.GetCurrencyInfo`, `GetCurrencyInfoFromLink`,
/// and `GetCurrencyContainerInfo`. Matches the 25-field retail struct;
/// most fields default to 0 / false for simplicity.
#[derive(Debug, Clone)]
pub struct CurrencyInfo {
    pub currency_id: i32,
    pub name: String,
    pub description: String,
    pub icon_file_id: u32,
    pub quantity: i32,
    pub max_quantity: i32,
    pub quality: i32,
    pub is_header: bool,
    pub is_header_expanded: bool,
    pub is_show_in_backpack: bool,
    pub discovered: bool,
    pub can_earn_per_week: bool,
    pub max_weekly_quantity: i32,
    pub quantity_earned_this_week: i32,
    pub is_account_transferable: bool,
    pub is_account_wide: bool,
    pub is_tradeable: bool,
    pub is_type_unused: bool,
    pub currency_list_depth: i32,
    pub recharging_amount_per_cycle: i32,
    pub recharging_cycle_duration_ms: i32,
    pub total_earned: i32,
    /// Amount earned this season; the Mists tooltip shows it.
    pub season_quantity: i32,
    pub tracked_quantity: i32,
    pub transfer_percentage: Option<f64>,
    pub use_total_earned_for_max_qty: bool,
}

impl Default for CurrencyInfo {
    fn default() -> Self {
        Self {
            currency_id: 0,
            name: String::new(),
            description: String::new(),
            icon_file_id: 0,
            quantity: 0,
            max_quantity: 0,
            quality: 0,
            is_header: false,
            is_header_expanded: false,
            is_show_in_backpack: false,
            discovered: true,
            can_earn_per_week: false,
            max_weekly_quantity: 0,
            quantity_earned_this_week: 0,
            is_account_transferable: false,
            is_account_wide: false,
            is_tradeable: false,
            is_type_unused: false,
            currency_list_depth: 0,
            recharging_amount_per_cycle: 0,
            recharging_cycle_duration_ms: 0,
            total_earned: 0,
            season_quantity: 0,
            tracked_quantity: 0,
            transfer_percentage: None,
            use_total_earned_for_max_qty: false,
        }
    }
}

/// A transmog appearance source (one way to obtain a visual appearance).
///
/// WoW's transmog system has three levels:
/// - **Visual**: the actual look (shared across items with identical models)
/// - **Source**: a specific item that grants a visual (e.g. "Heroic Garrosh's Helmet")
/// - **Category**: equipment slot grouping (Head=1, Shoulder=2, ..., MainHand=12, etc.)
#[derive(Debug, Clone)]
pub struct TransmogAppearance {
    pub source_id: i32,
    pub visual_id: i32,
    pub category_id: i32,
    pub item_id: i32,
    pub is_collected: bool,
    /// Source type from Enum.TransmogSource (Boss Drop=1, Quest=2, Vendor=3, etc.)
    pub source_type: i32,
    /// Item modification ID (difficulty variant: Normal=0, Heroic=1, Mythic=3, etc.)
    pub item_mod_id: i32,
    /// Inventory type from the supplied item record, when available.
    pub inventory_type: Option<i32>,
}

/// The player's own Group Finder listing, set by `C_LFGList.CreateListing` /
/// `UpdateListing` (`LfgListingCreateData`) and read by `GetActiveEntryInfo`.
#[derive(Debug, Clone)]
pub struct LfgActiveEntry {
    pub activity_ids: Vec<u32>,
    pub scenario_id: Option<u32>,
    pub quest_id: Option<i32>,
    pub auto_accept: bool,
    pub cross_faction_listing: bool,
    pub private_group: bool,
    pub new_player_friendly: bool,
    /// `Enum.LFGEntryPlaystyle`.
    pub playstyle: i32,
    /// `Enum.LFGEntryGeneralPlaystyle`.
    pub general_playstyle: i32,
    /// `Enum.LFGEntryVoiceMode`; 0 (None) on clients without the enum.
    pub voice_mode: i32,
    pub required_dungeon_score: f64,
    pub required_item_level: f64,
    pub required_pvp_rating: f64,
    /// Server moderation flag; listings start uncensored.
    pub censored: bool,
    pub created_at: std::time::Instant,
    /// Title, comment and voice text captured from the creation fields.
    pub text: crate::c_api::c_lfg_list_creation::CreationText,
}

/// A premade group listing in the Group Finder.
///
/// Backs `C_LFGList.GetSearchResultInfo` and `GetSearchResultMemberCounts`.
/// `members` is the one source of the group size, the role counts and the class counts.
#[derive(Debug, Clone, Default)]
pub struct PremadeListing {
    pub metadata: crate::c_api::c_lfg_list_search::SearchMetadata,
    pub search_result_id: u32,
    pub name: String,
    pub comment: String,
    pub leader_name: String,
    pub activity_id: u32,
    pub max_members: i32,
    /// VOIP server URL or short label; empty string when none.
    /// Blizzard's UI checks `voiceChat ~= ""` to decide whether to show
    /// the headphone icon, so a bool would never trigger the right path.
    pub voice_chat: String,
    pub auto_accept: bool,
    /// Delisted by the host. A full group is delisted too; read [`Self::refusal`].
    pub is_delisted: bool,
    /// Stable group identifier — looked up by the search panel's per-result
    /// decline cache (`LFGListFrame.declines[searchResultInfo.partyGUID]`).
    pub party_guid: String,
    /// `Enum.LFGEntryGeneralPlaystyle`: 0=None, 1=Learning, 2=FunRelaxed,
    /// 3=FunSerious, 4=Expert.
    pub general_playstyle: i32,
    pub cross_faction_listing: bool,
    /// `PLAYER_FACTION_GROUP` index of the leader: 0=Horde, 1=Alliance.
    pub leader_faction_group: i32,
    /// `LfgSearchResultPlayerInfo` rows in member-index order. Change them with
    /// [`Self::set_members`] or [`Self::set_num_members`].
    pub members: Vec<crate::c_api::c_lfg_list_members::LfgSearchMember>,
}

impl PremadeListing {
    /// The answer of the simulated server to an application that the listing does not accept. INFERRED: the
    /// server delists a full group (client text: "%s" is full and has been delisted.). The client itself
    /// does not compare the counts (VERIFIED on Retail, clean room answer 580).
    pub fn refusal(&self) -> Option<&'static str> {
        if self.max_members > 0 && self.num_members() >= self.max_members {
            Some("declined_full")
        } else if self.is_delisted {
            Some("declined_delisted")
        } else {
            None
        }
    }

    pub fn num_members(&self) -> i32 {
        self.members.len() as i32
    }

    /// The members with a role: `TANK`, `HEALER`, `DAMAGER`, or `NOROLE` for all others.
    pub fn members_with_role<'a>(
        &'a self,
        role: &'a str,
    ) -> impl Iterator<Item = &'a crate::c_api::c_lfg_list_members::LfgSearchMember> {
        self.members
            .iter()
            .filter(move |member| listed_role(&member.assigned_role) == role)
    }

    pub fn role_count(&self, role: &str) -> i32 {
        self.members_with_role(role).count() as i32
    }

    /// Replace the members. The listing shows the name of the new leader.
    pub fn set_members(&mut self, members: Vec<crate::c_api::c_lfg_list_members::LfgSearchMember>) {
        if let Some(name) = members
            .iter()
            .find(|member| member.is_leader)
            .and_then(|member| member.name.as_ref())
        {
            self.leader_name.clone_from(name);
        }
        self.members = members;
    }

    /// Change the group size. INFERRED: a group of five looks for one tank and one healer first; each
    /// other new member is a damage dealer, and those leave first.
    pub fn set_num_members(&mut self, count: i32) {
        let count = count.max(0) as usize;
        while self.members.len() > count {
            self.remove_member();
        }
        while self.members.len() < count {
            self.add_example_member(self.wanted_role());
        }
    }

    fn wanted_role(&self) -> &'static str {
        let is_party = self.max_members == 5;
        ["TANK", "HEALER"]
            .into_iter()
            .find(|role| is_party && self.role_count(role) == 0)
            .unwrap_or("DAMAGER")
    }

    /// The first member of a listing is its leader.
    pub fn add_example_member(&mut self, role: &str) {
        let place = self.role_count(role) as usize;
        let mut member = crate::c_api::c_lfg_list_members::LfgSearchMember::example(role, place);
        if self.members.is_empty() {
            member.is_leader = true;
            member.name = Some(self.leader_name.clone());
        }
        self.members.push(member);
    }

    /// The leader leaves last.
    fn remove_member(&mut self) {
        let leaves = ["DAMAGER", "NOROLE", "HEALER", "TANK"]
            .into_iter()
            .find_map(|role| {
                self.members.iter().rposition(|member| {
                    !member.is_leader && listed_role(&member.assigned_role) == role
                })
            });
        self.members.remove(leaves.unwrap_or(0));
    }
}

fn listed_role(assigned_role: &str) -> &str {
    match assigned_role {
        "TANK" | "HEALER" | "DAMAGER" => assigned_role,
        _ => "NOROLE",
    }
}

/// Player-side filter state for the Group Finder search panel,
/// returned by `C_LFGList.GetAdvancedFilter`.
///
/// The default (all-false / zero / empty) is permissive: every helper
/// the panel calls (`...DifficultyNoneChecked`, `...PlaystyleNoneChecked`)
/// returns true, so `EntryStillSatisfiesFilters` passes every search
/// result. Tests / admin verbs may flip individual fields to model a
/// player who has narrowed their search.
#[derive(Debug, Clone, Default)]
pub struct LfgAdvancedFilter {
    pub needs_tank: bool,
    pub needs_healer: bool,
    pub needs_damage: bool,
    pub needs_my_class: bool,
    pub has_tank: bool,
    pub has_healer: bool,
    pub minimum_rating: i32,
    /// `groupFinderActivityGroupID` allow-list. Empty means "any".
    pub activities: Vec<u32>,
    pub difficulty_normal: bool,
    pub difficulty_heroic: bool,
    pub difficulty_mythic: bool,
    pub difficulty_mythic_plus: bool,
    /// `Enum.LFGEntryGeneralPlaystyle` flags 1..4 (Learning, FunRelaxed,
    /// FunSerious, Expert).
    pub general_playstyle1: bool,
    pub general_playstyle2: bool,
    pub general_playstyle3: bool,
    pub general_playstyle4: bool,
}

/// A pending application the player has submitted to a premade listing.
///
/// Backs `C_LFGList.GetApplications` and `GetApplicationInfo`. Created by
/// `ApplyToGroup`. `start_time` is captured at submission so the panel's
/// `appDuration` countdown (`GetTime() + appDuration`) animates correctly.
#[derive(Debug, Clone)]
pub struct LfgApplication {
    pub application_id: u64,
    pub search_result_id: u32,
    /// Application status. Canonical values used by the panel:
    /// `"none"`, `"applied"`, `"invited"`, `"inviteaccepted"`,
    /// `"invitedeclined"`, `"declined"`, `"declined_full"`,
    /// `"declined_delisted"`, `"timedout"`, `"cancelled"`, `"failed"`.
    pub status: String,
    pub pending_status: Option<String>,
    pub start_time: f64,
    pub duration: f64,
    /// Selected role: `"TANK"`, `"HEALER"`, `"DAMAGER"`, or empty when
    /// none chosen.
    pub role: String,
}

/// A supplied stationery catalog entry.
#[derive(Debug, Clone)]
pub struct MailStationery {
    pub name: String,
    pub texture: MailStationeryTexture,
    pub cost: Option<f64>,
}

#[derive(Debug, Clone)]
pub enum MailStationeryTexture {
    Path(String),
    FileId(f64),
}

/// An item attachment in a mail message.
#[derive(Debug, Clone)]
pub struct MailAttachment {
    pub item_id: u32,
    pub count: i32,
    pub quality: i32,
    /// The sent item with its link, durability and identity; supplied mail has none.
    pub owned_item: Option<BagItem>,
}

impl MailAttachment {
    pub fn link(&self, sim: &crate::lua_api::SimState) -> Option<String> {
        use crate::c_api::item_spell::{container_item_link, item_link_for_id};
        match &self.owned_item {
            Some(item) => container_item_link(sim, item),
            None => item_link_for_id(sim, self.item_id),
        }
    }
}

/// Copy of an attached item. The item itself stays locked in its bag slot until it is sent.
#[derive(Debug, Clone)]
pub struct MailDraftAttachment {
    pub item: BagItem,
    pub quality: i32,
}

impl MailDraftAttachment {
    pub fn projection(&self) -> MailAttachment {
        MailAttachment {
            item_id: self.item.item_id,
            count: self.item.stack_count,
            quality: self.quality,
            owned_item: Some(self.item.clone()),
        }
    }
}

/// Purchase terms retained independently of the claimable attachment.
#[derive(Debug, Clone, Copy)]
pub struct BuyerInvoice {
    pub item_id: u32,
    pub count: i32,
    pub paid: i64,
}

/// A mail message in the player's inbox.
#[derive(Debug, Clone)]
pub struct MailMessage {
    pub id: u64,
    pub sender: String,
    pub subject: String,
    pub body: String,
    pub money: u64,
    pub cod_amount: u64,
    pub items: Vec<MailAttachment>,
    pub buyer_invoice: Option<BuyerInvoice>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub crafting_order: Option<CraftingOrderMail>,
    pub days_left: f32,
    pub was_read: bool,
    pub was_returned: bool,
    pub text_copy_eligible: bool,
    pub text_copied: bool,
    pub can_reply: bool,
    /// Number of the `Stationery` row; it gives the icon, the background and the GM mark.
    pub stationery: u32,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Debug, Clone, Default)]
pub struct CraftingOrderMail {
    pub reason: i32,
    pub recipe_name: String,
    pub commission_paid: Option<u64>,
    pub crafter_note: Option<String>,
    pub crafter_guid: Option<String>,
    pub crafter_name: Option<String>,
    pub customer_guid: Option<String>,
    pub customer_name: Option<String>,
}

impl MailMessage {
    pub fn can_copy_text(&self) -> bool {
        self.text_copy_eligible && !self.text_copied && !self.is_gm()
    }

    pub fn letter_stationery(&self) -> Option<LetterStationery> {
        letter_stationery(self.stationery)
    }

    pub fn is_gm(&self) -> bool {
        self.stationery == GM_STATIONERY
    }

    /// The item whose icon the inbox row shows. More than one attachment shows a package
    /// (VERIFIED answer 447; ASSUMPTION for Wrath, Era and Anniversary).
    pub fn package_item(&self) -> Option<u32> {
        const PACKAGE_ITEM: u32 = 6253;
        match self.items.as_slice() {
            [] => None,
            [only] => Some(only.item_id),
            _ => Some(PACKAGE_ITEM),
        }
    }

    /// Nobody can answer the letter of a game master.
    pub fn accepts_reply(&self) -> bool {
        self.can_reply && !self.is_gm()
    }
}

/// Explicit guild-bank tab snapshot; no tab is supplied by default.
#[derive(Debug, Clone)]
pub struct GuildBankTab {
    pub name: String,
    pub icon: String,
    pub is_viewable: bool,
    pub can_deposit: bool,
    pub withdrawal_limit: i32,
    pub remaining_withdrawals: i32,
    pub is_filtered: bool,
}

/// A loot-window entry.
///
/// Round 6-B §1: the native entry carries a kind byte (item `0`, currency
/// non-zero), and the loot-item and loot-currency tooltip getters are mutually
/// exclusive per slot because each reads a different member of the same entry.
#[derive(Debug, Clone)]
pub enum LootSlot {
    Item(BagItem),
    /// Currency row identity and the tooltip quantity supplied for it.
    Currency {
        currency_id: i32,
        quantity: i32,
    },
    /// Money on the corpse, in copper (Wrath loot window).
    Coin {
        copper: u64,
    },
}

/// An equipped item in an inventory slot. Its enchant and gems are in the link:
/// see `EquippedItem::enchant_id` and `EquippedItem::gem_ids`.
#[derive(Debug, Clone)]
pub struct EquippedItem {
    /// Simulator-owned identity, retained when the item changes location.
    pub owned_identity: Option<u64>,
    pub item_id: u32,
    /// The item's own link; `None` shows the catalog link.
    pub hyperlink: Option<String>,
    pub applied_transmog: Option<AppliedTransmog>,
}

impl EquippedItem {
    /// A plain item: catalog link, no identity, no transmog.
    pub fn new(item_id: u32) -> Self {
        Self {
            owned_identity: None,
            item_id,
            hyperlink: None,
            applied_transmog: None,
        }
    }
}

/// Server-received active group vote and the local player's response.
#[derive(Debug, Clone)]
pub struct LfgBootProposal {
    pub target: String,
    pub reason: String,
    pub total_votes: u32,
    pub boot_votes: u32,
    pub time_left: f64,
    pub vote: Option<bool>,
}
