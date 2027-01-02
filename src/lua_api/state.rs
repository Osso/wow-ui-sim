pub use crate::c_api::c_character_services::CharacterServicesState;
pub use sim_base::lua_api::state::CinematicFinishRecord;
pub use sim_base::lua_api::state::CinematicRecord;
pub use sim_base::lua_api::state::EmoteRequest;
pub use sim_base::lua_api::state::MoviePlaybackState;
#[cfg(feature = "client-wrath")]
pub use sim_base::lua_api::state::WrathUnitTapState;
pub use sim_combat::lua_api::state::QuestScenario;

pub use super::interaction_npc::{CurrentNpc, NpcIdentity};

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub use crate::c_api::c_pvp::{PvpBrawlInfo, SpecialEventBrawlInfo};
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub use crate::c_api::c_transmog_collection::AppearanceSourceInfo;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub use crate::c_api::c_transmog_outfit_info::ViewedOutfitSlotInfo;

// Re-export game data types so existing `crate::lua_api::state::X` imports keep working.
pub use super::game_data::SpellCooldownState;
pub use super::game_data::{AuraIcon, AuraInfo};
pub use super::game_data::{
    CLASS_LABELS, CastTargetSnapshot, CastingState, EmpowerTiming, PartyMember, RACE_DATA,
    ROT_DAMAGE_LEVELS, SubgroupMemberRecord, SubgroupOwnerRoster, XP_LEVELS, client_classes,
    tick_party_health,
};
pub use super::state_types::{
    AchievementComparisonData, AchievementEligibilityCriterion, AchievementEligibilityInputs,
    AchievementEligibilityNode, AchievementEligibilityOperation, AchievementGuildRep,
    AchievementInfo, AchievementSearchState, AchievementStatistic, AddonEnableSnapshot, AddonInfo,
    AddonPerformanceMessageKey, AddonRuntimeMetrics, AppFrameMetrics, AreaPoiInfo,
    AuctionBrowseResult, AuctionItemClassFilter, AuctionReplicateItem, AuctionRowInfo,
    AuctionSellQuote, AuctionSellQuoteKind, AuctionSortSpec, AzeriteEssenceInfo,
    AzeriteEssenceMilestoneInfo, AzeriteEssenceState, BarberShopAlternateFormRace,
    BarberShopCategory, BarberShopCharacterData, BarberShopOption, BarberShopState, BidAuction,
    BnetBlockedEntry, BnetFriend, BnetFriendInvite, BnetGameAccount, BrowseQuery,
    CharacterNameSeparator, ChatBubble, CollectionAction, CommodityPurchaseQuote,
    CommoditySearchResultInfo, CommoditySearchResults, CraftingState, CurrencyInfo, CursorInfo,
    CursorItemOrigin, DeathRecapEntry, DeathRecapEventInfo, EquipmentManagerState, EquipmentSet,
    EquippedItem, GreatVaultActivity, GreatVaultActivityReward, GroupMemberCountsMember,
    GroupMemberCountsState, GuildBankRankPermissions, GuildBankTab, GuildEvent, GuildMember,
    GuildNewsRow, GuildRank, HeirloomData, ItemSearchKey, ItemSearchResultInfo, ItemSearchResults,
    KillingBlowInfo, LegacyAuctionCategory, LegacyAuctionQuery, LegacyAuctionSort,
    LegacyAuctionState, LfdDungeonInfo, LfgActivityGroupInfo, LfgActivityInfo, LfgAdvancedFilter,
    LfgApplication, LfgBootProposal, LfgCategoryInfo, LfgRoleSelection, LfgTooltipReward,
    LfgTooltipRewardGroup, LoadDiagnosticAttribution, LoadDiagnostics, LootHistoryState,
    LootRollEligibility, LootRollInfo, LootRollTexture, LootSlot, LuaErrorRecord, MacroInfo,
    MapChildRect, MapData, MapRect, MirrorTimer, MissingRequirement, MissingRequirementKind,
    MovementState, MythicPlusAffix, MythicPlusRatingMapSummary, MythicPlusRatingSummary,
    MythicPlusRun, MythicPlusState, MythicPlusWeeklyBest, NilSymbolAccess, NilSymbolEnvironment,
    NilSymbolObservation, NilSymbolObservationKind, OwnedAuction, OwnedKeystone, PendingTimer,
    PetJournalOwnedFlags, PlayerChoiceInfo, PlayerChoiceOptionButtonInfo, PlayerChoiceOptionInfo,
    PlayerChoiceOptionRewardInfo, PlayerChoiceRewardCurrencyInfo, PlayerChoiceRewardItemInfo,
    PlayerChoiceRewardReputationInfo, PlayerChoiceState, PlayerState, PlayerXpState,
    ProvingGroundsWave, PvpHonorState, SEEDED_LOCAL_CHARACTER_GUID, SEEDED_LOCAL_CHARACTER_NAME,
    SavedInstanceEncounter, SavedInstanceRow, SavedWorldBoss, ScenarioMapIcon, ScenarioMapPois,
    ScenarioState, ScenarioStep, SecondaryPowerState, SocialFriend, SocialRestrictionsState,
    SummonRequestState, TokenAuctionInfo, ToyData, WarbandSceneData, WorldState, WowTokenState,
};
#[cfg(feature = "explicit-stat-inputs")]
pub use super::state_types::{EffectiveAttackPower, PowerRegen, WeaponAttackPower};
pub use super::tracked_recipes::TrackedRecipes;
pub use sim_input::TargetInfo;
#[cfg(modern_retail_api)]
pub use sim_input::{NearestTargetUnit, NearestTargetWorld};
pub use sim_inventory::{AppliedTransmog, BagItem};

// Per-frame side-table state (quest blobs, UnitPositionFrame, etc.)
// lives in `frame_substates.rs`; re-exported for existing
// `crate::lua_api::state::X` call sites.
pub use super::frame_substates::{
    FogOfWarFrameState, PendingPlayerReport, QuestBlobState, UnitPositionFrameState,
    UnitPositionPlayerPingTexture, UnitPositionUnit,
};
pub(crate) mod classic_bag_layout;
mod sim_state;
mod support_types;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use super::state_types::CraftingOrderMail;
pub use super::state_types::{
    FriendOfFriend, GuildRecipeMember, LfgLocaleProvider, MountDisplayRow, MountLinkAppearance,
    RetailMountLinkInputs, RewardPack,
};
pub use crate::c_api::c_click_bindings::ClickBindingInfo;
pub(crate) use sim_state::RegisteredLoadWith;
pub use sim_state::SimState;
pub use support_types::*;

// Small admin-facing state structs (NetStats, ModifierKeys,
// PetBattleState, LfgListCounts,
// Keybindings) live in `sim_substates.rs`; re-exported here so existing
// `crate::lua_api::state::X` call sites keep working.
#[cfg(feature = "client-wrath")]
pub use super::sim_substates::WrathQuestRow;
pub use super::sim_substates::{
    ArchaeologyArtifact, ArchaeologyRace, ArchaeologyState, ArrowCalloutInfo, ArrowCalloutState,
    ArtifactAppearanceInfo, ArtifactAppearanceSetInfo, ArtifactArtInfo, ArtifactPowerInfo,
    BattlefieldQueue, BattlefieldStatus, BattlemasterOffer, ChatChannel, ChatWindow, ColorRgb,
    FactionEntry, GameClock, GardenwealdState, GossipOption, GossipQuestRow, GossipState,
    Keybindings, LfgListCounts, LootMethodState, MessageLogEntry, MetaPowerEntry, ModifierKeys,
    MouseButtons, NetStats, PetOrder, PetSpell, PetState, PetVitals, QuestBounty, QuestLogEntry,
    QuestLogState, QuestRewardCurrency, QuestRewardItem, QuestRewardSkill, QuestRewardSpell,
    QuestRewardValues, RatedQueue, RelicSlotInfo, SelectedArtifact, TorghastState, TradeState,
    ViewedArtifactState, VoiceChannel, VoiceChatState, VoiceMember, WowLabsAreaInfo,
    WowLabsCircleInfo, WowLabsDataManagerState, WowLabsMatchmakingState, WowLabsPartyInvite,
    WowLabsPartyMember, WowLabsPoint, WowLabsState,
};
#[cfg(not(feature = "client-wrath"))]
pub use super::sim_substates::{PetBattlePet, PetBattleState};

pub use sim_game_rules::{GameRuleKey, GameRuleValue, GameRulesState};
