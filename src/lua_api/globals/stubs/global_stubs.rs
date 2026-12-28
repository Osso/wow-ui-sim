//! Static stub tables and registration for top-level global functions.

use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;

use crate::c_api::number_argument::{NumberKind, read_usage_number};
use crate::client_profile::ACTIVE;
use crate::lua_api::workarounds::CLASSIC_EXPANSION_LEVEL;

use super::{is_nil_global, set_global_fn, stub_false, stub_nil, stub_true, stub_zero};

const NUM_EXPANSIONS: f64 = 11.0;

static GLOBAL_NIL_STUBS: &[&str] = &[
    "AddFriend",
    "AgreeToSurvey",
    "AscendToRank",
    "AuctionHouseShowAuctionator",
    "CameraZoomIn",
    "CameraZoomOut",
    "CheckCharacterUndeleteCooldown",
    "ClearCursor",
    "ClearInspectPlayer",
    "CollapseSkillHeader",
    "ConfirmBossEmote",
    "DismissSummon",
    "DoEmote",
    "ExpandSkillHeader",
    "ForceTaint",
    "DropCursorMoney",
    "InspectUnit",
    "LeaveMythicPlusGroup",
    "LogoutStatusFrame_StartLogout",
    "LootSlot",
    "MacroFrameTab_OnClick",
    "OpenWorldMap",
    "PlayMusic",
    "PlaySoundFile",
    "RaidGroupSetRole",
    "ReportCheating",
    "RequestInspectData",
    "RequestGuildPartyState",
    #[cfg(not(feature = "retail-12-1-5"))]
    "RequestLFDPartyLockInfo",
    #[cfg(not(feature = "retail-12-1-5"))]
    "RequestLFDPlayerLockInfo",
    "RequestPVPOptionsEnabled",
    "RequestPVPRewards",
    "RequestRandomBattlegroundInstanceInfo",
    "RequestRatedInfo",
    // RequestPartyLootMethod is SimState-backed in globals::real::loot_method, not a stub.
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    "RequestRaidInfo",
    // QuestMapFrame::UpdatePOIs still calls this legacy helper after
    // QuestMapUpdateAllQuests; the sim's quest blob rendering is state-backed
    // already, so no extra work is needed here.
    "QuestPOIUpdateIcons",
    "GetUnitPowerBarInfo",
    "GetWorldMapActionButtonSpellInfo",
    "ResetCameraPosition",
    "SetActionBarToggles",
    "SetChannelPassword",
    "SetInsertItemsLeftToRight",
    "SetLootThreshold",
    "SetPartyLeader",
    "SetRaidSubgroup",
    // SetSelectedFaction (classic clients) is SimState-backed in faction_probes.rs, not a stub.
    "SetUnitCritterKillCount",
    "SetView",
    // SetWatchedFaction exists on Wrath only, SimState-backed in faction_probes.rs.
    "ShowingCinematic",
    "SortBags",
    "SortReagentBag",
    "SwitchAchievementSearchTab",
    "PlayerFrame_AttachCastBar",
    "PlayerFrame_DetachCastBar",
    "StopCinematic",
    "StopMusic",
    "SwapActionSlots",
    "SwapRangedWeapon",
    "TaxiNodeSetFocus",
    "UnlearnSkill",
    "UnloadUnit",
    "UnmuteFriend",
    "UntrackAchievement",
    "UpdateTransmogrifyOutfit",
    "UseAction",
    "WardrobeFrame_OpenTransmogToItem",
];

static GLOBAL_FALSE_STUBS: &[&str] = &[
    "AreNewRecruitTutorialsEnabled",
    "CanComplainChat",
    "CanComplainMail",
    #[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
    "CanPartyLFGBackfill",
    "CanSendAuctionQuery",
    "CanShowAchievementUI",
    "CanUseLanguage",
    "DoesCurrentZoneHaveDungeon",
    "GetCVarBool",
    // GetLFGDungeonEncounterInfo is SimState-backed in
    // battlefield_lfg_probes.rs, not a stub.
    "HasLFGRestrictions",
    #[cfg(not(modern_retail_api))]
    "InActiveBattlefield",
    #[cfg(not(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )))]
    "IsCharacterNewlyBoosted",
    // GetLootMethod / GetMasterLooterThreshold are SimState-backed in
    // globals::real::loot_method, not stubs.
    "InCinematic",
    // IsOnGroundFloorInJailersTower is SimState-backed in torghast.rs, not a stub.
    "IsInCinematicScene",
    // IsShiftKeyDown is SimState-backed in globals::real::modifier_keys, not a stub.
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    "IsThreatWarningEnabled",
    "NeedToDisplayDisclaimer",
    // PetUsesPetFrame is SimState-backed in globals::real::pet_bar, not a stub.
    "PlayerIsPVPInactive",
    "SupportsClipCursor",
    "ShouldShowMawBuffs",
    // PlayerIsTimerunning is SimState-backed in rilua_timerunning.rs, not a stub.
    "ShouldShowLevelSquishDialog",
    "UnitCanAssist",
    "UnitDistanceSquared",
    "UnitInAura",
    "UnitIsOtherPlayersPet",
    "UnitIsBattlePet",
    "UnitIsBattlePetCompanion",
    "UnitIsOtherPlayersBattlePet",
    "UnitIsWildBattlePet",
    "UnitIsBossMob",
    "UnitIsQuestBoss",
    "UnitIsTapDenied",
    "UnitLeadsAnyGroup",
    "UnitPVPName",
    "UnitPlayerControlled",
];

static GLOBAL_ZERO_STUBS: &[&str] = &[
    // GetActionCooldown is SimState-backed in cooldown_probes.rs, not a stub.
    // Removed in 8.3.0; classic clients retain the legacy global.
    #[cfg(not(feature = "retail-12-0-0"))]
    "GetAuctionHouseDepositRate",
    // GetBackpackCurrencyInfo is profile-wrapped over C_CurrencyInfo.
    // GetBattlefieldInstanceRunTime / GetBattlefieldStatus are
    // SimState-backed in battlefield_lfg_probes.rs, not stubs.
    // GetContainerNumFreeSlots is SimState-backed in inventory_counts.rs,
    // not a stub.
    #[cfg(not(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever",
        feature = "client-wrath",
        feature = "client-mists"
    )))]
    "GetCurrentArenaSeason",
    "GetCurrentGuildBankTab",
    // GetCursorPosition is SimState-backed in real/mouse_probes.rs, not a stub.
    // GetArenaOpponentSpec lives in workarounds::temporary, not a
    // generated zero stub.
    // GetFactionInfoByID exists on the classic clients only, in faction_probes.rs.
    // GetGossipNumOptions / GetGossipNumAvailableQuests /
    // GetGossipNumActiveQuests are SimState-backed in real/gossip_probes.rs,
    // not stubs.
    // GetChannelName is SimState-backed in channel_verbs.rs, not a stub.
    "GetCameraZoom",
    "GetGuildBankTabCost",
    "GetGuildBankTabInfo",
    "GetGuildBankText",
    // GetGuildFactionInfo (classic clients) is SimState-backed in faction_probes.rs, not a stub.
    // GetGuildRosterInfo / GetGuildRosterMOTD / GetGuildRosterSize are
    // SimState-backed in guild_probes.rs, not stubs.
    "GetGuildTabardInfo",
    // GetInstanceInfo is SimState-backed in instance_info.rs, not a stub.
    // GetInventoryItemCooldown is SimState-backed in cooldown_probes.rs,
    // not a stub.
    // GetLFGDungeonInfo / GetLFGDungeonNumEncounters / GetLFGMode are
    // SimState-backed in battlefield_lfg_probes.rs, not stubs.
    // GetMerchantNumItems is SimState-backed in inventory_counts.rs, not a stub.
    // GetMirrorTimerInfo / GetMirrorTimerProgress are SimState-backed in
    // instance_info.rs, not stubs.
    // GetMouseFocus is SimState-backed in mouse_probes.rs, not a stub.
    "GetNextInteractUnit",
    // GetNumAuctionItems is SimState-backed in inventory_counts.rs, not a stub.
    // GetNumClasses is SimState-backed in social_probes.rs, not a stub.
    // GetNumGroupMembers / GetNumPartyMembers / GetNumRaidMembers /
    // GetNumSubgroupMembers are SimState-backed in group_queries.rs,
    // not stubs.
    "GetNumGuildBankTabs",
    // GetNumGuildMembers is SimState-backed in guild_probes.rs, not a stub.
    // GetNumLootItems is SimState-backed in inventory_counts.rs, not a stub.
    // GetNumQuestLogEntries is SimState-backed in quest_surface.rs, not a stub.
    // GetNumShapeshiftForms is SimState-backed in social_probes.rs, not a stub.
    // GetNumSpellTabs is spellbook-backed in real/spell_tabs.rs.
    // GetNumSkillLines / GetNumTalentTabs live in workarounds::temporary,
    // not generated zero stubs.
    // GetNumTitles is SimState-backed in social_probes.rs, not a stub.
    // GetPetExperience / GetPetHappiness / GetPetLoyalty /
    // GetPetTimeInCombat are SimState-backed in real/pet_stats.rs, not stubs.
    // GetPvpTalentSlotInfo lives in workarounds::temporary, not a
    // generated nil/default stub.
    // GetQuestLogTimeLeft / QuestMapUpdateAllQuests are SimState-backed in
    // quest_surface.rs, not stubs.
    // GetRaidRosterInfo is SimState-backed in group_queries.rs, not a stub.
    "GetRelicSlotType",
    // GetRestState is SimState-backed in real/xp_honor_rest.rs, not a stub.
    // GetSelectedSkill / GetSkillLineInfo live in workarounds::temporary,
    // not generated zero/nil stubs.
    "GetSelectedSocial",
    // GetSpellAutocast / GetSpellBonusDamage / GetSpellBonusHealing /
    // GetSpellCooldown / GetSpellLevelLearned are SimState-backed in
    // cooldown_probes.rs, not stubs.
    // GetSpellTabInfo is spellbook-backed in real/spell_tabs.rs.
    // GetTalentInfo lives in workarounds::temporary, not a generated nil stub.
    "GetSummonConfirmSummoner",
    "GetSummonConfirmTimeLeft",
    // GetTitleName is SimState-backed in social_probes.rs, not a stub.
    "GetTradeSkillInfo",
    // GetTradePlayerItemInfo / GetTradeTargetItemInfo are SimState-backed
    // in trade_verbs.rs, not stubs.
    // GetXPExhaustion is SimState-backed in real/xp_honor_rest.rs, not a stub.
    // UnitArmor / UnitAttackBothHands / UnitAttackPower / UnitAttackSpeed /
    // UnitRangedAttack / UnitCriticalStrike / UnitDamage /
    // UnitDefense / UnitDefenseSkill / UnitDodge / UnitParry / UnitSpellHaste / UnitStat /
    // UnitResistance / UnitRangedAttackPower / UnitRangedCriticalStrike /
    // UnitRangedDamage / UnitReaction / UnitHealthMax / UnitPowerMax /
    // UnitXP / UnitXPMax are SimState-backed in unit_stats.rs, not stubs.
    "UnitBattlePetLevel",
    "UnitBattlePetType",
    "UnitIsAFK",
    "UnitIsDND",
    "UnitIsUnit",
];

static GLOBAL_CUSTOM_STUBS: &[(&'static str, RustFn)] = &[
    ("GetActionBarToggles", stub_action_bar_toggles),
    ("GetReadyCheckStatus", stub_nil),
    ("GetReadyCheckTimeLeft", stub_zero),
    // GetRestrictedAccountData is SimState-backed in real/xp_honor_rest.rs.
    ("GetClassicExpansionLevel", stub_current_expansion_level),
    ("ClassicExpansionAtLeast", classic_expansion_at_least),
    ("ClassicExpansionAtMost", classic_expansion_at_most),
    // GetCurrentRegion is SimState-backed in real/region.rs, not a stub.
    #[cfg(not(feature = "retail-12-1-5"))]
    ("GetServerExpansionLevel", stub_server_expansion_level),
    ("GetNumExpansions", stub_num_expansions),
    // Transmog wardrobe needs `IsUnitModelReadyForUI("player")` to return
    // true so model-reload paths progress instead of bailing out. We don't
    // simulate model load timing — the model is always "ready".
    ("IsUnitModelReadyForUI", stub_true),
    // GetUICameraInfo returns nothing; callers nil-check the first return
    // and skip the camera setup branch when unset. This is fine for a
    // headless 2D simulator that doesn't render 3D models anyway.
    ("GetUICameraInfo", stub_nil),
];

fn stub_current_expansion_level(state: &mut LuaState) -> rilua::LuaResult<u32> {
    state.push(rilua::Val::Num(CLASSIC_EXPANSION_LEVEL));
    Ok(1)
}

/// The server runs the expansion of the client, so that ReputationFrame.lua sees an
/// owned current expansion. Forever 0: clean-room request 139.
#[cfg(not(feature = "retail-12-1-5"))]
fn stub_server_expansion_level(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let level = crate::client_profile::ACTIVE.current_expansion_level();
    state.push(rilua::Val::Num(f64::from(level)));
    Ok(1)
}

const AT_LEAST_USAGE: &str = "Usage: local isAtLeast = ClassicExpansionAtLeast(expansionLevel)";
const AT_MOST_USAGE: &str = "Usage: local isAtMost = ClassicExpansionAtMost(expansionLevel)";

/// VERIFIED (clean-room 413): Retail, PTR and Forever accept a level and do not compare it.
fn classic_expansion_at_least(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let level = match expansion_level_argument(state, AT_LEAST_USAGE) {
        // Era, Anniversary and Wrath were not examined: a wrong argument stays level 0 there.
        Err(_) if !ACTIVE.is_examined_client() => 0.0,
        level => level?,
    };
    let is_at_least = ACTIVE.shares_retail_12_api() || CLASSIC_EXPANSION_LEVEL >= level;
    state.push(rilua::Val::Bool(is_at_least));
    Ok(1)
}

fn classic_expansion_at_most(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let level = expansion_level_argument(state, AT_MOST_USAGE)?;
    let is_at_most = !ACTIVE.shares_retail_12_api() && CLASSIC_EXPANSION_LEVEL <= level;
    state.push(rilua::Val::Bool(is_at_most));
    Ok(1)
}

/// The whole number of the level argument.
fn expansion_level_argument(state: &LuaState, usage: &str) -> rilua::LuaResult<f64> {
    read_usage_number(state, 1, NumberKind::Uint32, usage).map(f64::trunc)
}

fn stub_num_expansions(state: &mut LuaState) -> rilua::LuaResult<u32> {
    state.push(rilua::Val::Num(NUM_EXPANSIONS));
    Ok(1)
}

fn stub_action_bar_toggles(state: &mut LuaState) -> rilua::LuaResult<u32> {
    for _ in 0..7 {
        state.push(rilua::Val::Bool(false));
    }
    Ok(7)
}

pub(super) fn register_global_stubs(state: &mut LuaState) {
    if crate::client_profile::ACTIVE.has_legacy_item_globals()
        && is_nil_global(state, "UseItemByName")
    {
        set_global_fn(state, "UseItemByName", stub_nil);
    }
    for &name in GLOBAL_NIL_STUBS {
        #[cfg(feature = "retail-12-0-0")]
        if crate::c_api::RETIRED_4_0_1_GLOBALS.contains(&name) {
            continue;
        }
        if is_nil_global(state, name) {
            set_global_fn(state, name, stub_nil);
        }
    }
    for &name in GLOBAL_FALSE_STUBS {
        if is_nil_global(state, name) {
            set_global_fn(state, name, stub_false);
        }
    }
    for &name in GLOBAL_ZERO_STUBS {
        if is_nil_global(state, name) {
            set_global_fn(state, name, stub_zero);
        }
    }
    for &(name, func) in GLOBAL_CUSTOM_STUBS {
        if is_nil_global(state, name) {
            set_global_fn(state, name, func);
        }
    }
    // Classic/Mists Blizzard UI calls this host layout callback from action
    // bars, arena frames, and managed power bars. The simulator's Rust layout
    // pass computes frame positions directly, so the Lua callback is a no-op.
    // Retail 12.1.0 removed the global.
    #[cfg(not(feature = "retail-12-1-0"))]
    if is_nil_global(state, "UIParent_ManageFramePositions") {
        set_global_fn(state, "UIParent_ManageFramePositions", stub_nil);
    }
    // 10.2.6 moved this global to C_RecruitAFriend; classic keeps its prior surface.
    #[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
    if is_nil_global(state, "CanSummonFriend") {
        set_global_fn(state, "CanSummonFriend", stub_false);
    }
}
