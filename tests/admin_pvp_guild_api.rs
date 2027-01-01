//! Tests for A_Admin PvP and Guild API.

use crate::common::guild::supply_default_guild;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

fn env_with_guild() -> WowLuaEnv {
    let env = env();
    supply_default_guild(&env);
    env
}

#[test]
fn test_admin_collections_pvp_method_surface_is_registered() {
    let env = env();
    let missing_method: Option<String> = env
        .eval(
            r#"
            local methods = {
                "AddTransmog",
                "RemoveTransmog",
                "AddTransmogAppearance",
                "SetTransmogForSlot",
                "CollectHeirloom",
                "UncollectHeirloom",
                "SetMountCollected",
                "SetPetCollected",
                "SetToyCollected",
                "SetCampsiteCollected",
                "SetAchievementEarned",
                "HasAchievement",
                "CollectMount",
                "UncollectMount",
                "CollectPet",
                "UncollectPet",
                "CollectToy",
                "UncollectToy",
                "CollectCampsite",
                "UncollectCampsite",
                "EarnAchievement",
                "SetPvPEnabled",
                "SetHonorLevel",
                "SetGuildInfo",
                "JoinGuild",
                "ClearGuild",
                "LeaveGuild",
            }

            for _, method in ipairs(methods) do
                if type(A_Admin[method]) ~= "function" then
                    return method
                end
            end

            return nil
        "#,
        )
        .unwrap();

    assert!(
        missing_method.is_none(),
        "missing A_Admin collections/PvP method: {missing_method:?}"
    );
}

// ============================================================================
// SetHonorLevel
// ============================================================================

/// VERIFIED on Mists (clean room answer 329, F): the client does not have the names. INFERRED on Era and
/// Anniversary; Wowless lists them for Retail, PTR and Forever only.
#[cfg(classic_client_api)]
#[test]
fn the_unit_honor_functions_are_absent() {
    env()
        .exec("assert(not (UnitHonor or UnitHonorLevel or UnitHonorMax))")
        .unwrap();
}

#[cfg(not(classic_client_api))]
#[test]
fn test_set_honor_level_unit_honor_level_returns_level() {
    let env = env();
    let level: i32 = env
        .eval(
            r#"
            A_Admin.SetHonorLevel(50)
            return UnitHonorLevel("player")
            "#,
        )
        .unwrap();
    assert_eq!(level, 50);
}

#[cfg(not(classic_client_api))]
#[test]
fn test_unit_honor_returns_zero() {
    let env = env();
    let honor: i32 = env.eval(r#"return UnitHonor("player")"#).unwrap();
    assert_eq!(honor, 0);
}

#[test]
fn power_bar_timer_info_gives_no_value_without_a_timer() {
    let env = env();
    env.exec(
        r#"
        assert(select('#', UnitPowerBarTimerInfo("player", 1)) == 0)
        assert(select('#', UnitPowerBarTimerInfo("party4")) == 0)
        assert(not pcall(UnitPowerBarTimerInfo))
        "#,
    )
    .unwrap();
}

#[test]
fn test_get_send_mail_price_returns_30() {
    let env = env();
    let price: i32 = env.eval("return GetSendMailPrice()").unwrap();
    assert_eq!(price, 30);
}

#[test]
fn test_get_web_ticket_returns_nil() {
    let env = env();
    let is_nil: bool = env.eval("return GetWebTicket() == nil").unwrap();
    assert!(is_nil);
}

#[test]
fn test_reset_cursor_does_not_error() {
    let env = env();
    env.eval::<()>("ResetCursor()").unwrap();
}

#[cfg(not(classic_client_api))]
#[test]
fn test_set_honor_level_zero() {
    let env = env();
    let level: i32 = env
        .eval(
            r#"
            A_Admin.SetHonorLevel(0)
            return UnitHonorLevel("player")
            "#,
        )
        .unwrap();
    assert_eq!(level, 0);
}

#[cfg(not(classic_client_api))]
#[test]
fn test_set_honor_level_max() {
    let env = env();
    let level: i32 = env
        .eval(
            r#"
            A_Admin.SetHonorLevel(500)
            return UnitHonorLevel("player")
            "#,
        )
        .unwrap();
    assert_eq!(level, 500);
}

#[cfg(not(classic_client_api))]
#[test]
fn test_set_honor_level_overwrites_previous() {
    let env = env();
    let level: i32 = env
        .eval(
            r#"
            A_Admin.SetHonorLevel(10)
            A_Admin.SetHonorLevel(75)
            return UnitHonorLevel("player")
            "#,
        )
        .unwrap();
    assert_eq!(level, 75);
}

// ============================================================================
// SetGuildInfo
// ============================================================================

#[test]
fn test_set_guild_info_get_guild_info_name() {
    let env = env();
    let guild_name: String = env
        .eval(
            r#"
            A_Admin.SetGuildInfo("Epic Guild", "Officer", 150)
            local guildName = GetGuildInfo("player")
            return guildName
            "#,
        )
        .unwrap();
    assert_eq!(guild_name, "Epic Guild");
}

#[test]
fn test_set_guild_info_is_in_guild_returns_true() {
    let env = env();
    let in_guild: bool = env
        .eval(
            r#"
            A_Admin.SetGuildInfo("Epic Guild", "Officer", 150)
            return IsInGuild()
            "#,
        )
        .unwrap();
    assert!(in_guild);
}

#[test]
#[cfg(feature = "client-wrath")]
fn test_set_guild_info_c_guild_is_in_guild_returns_true() {
    let env = env();
    let in_guild: bool = env
        .eval(
            r#"
            A_Admin.SetGuildInfo("Epic Guild", "Officer", 150)
            return C_Guild.IsInGuild()
            "#,
        )
        .unwrap();
    assert!(in_guild);
}

#[test]
fn test_set_guild_info_get_guild_info_rank() {
    let env = env();
    let (guild_name, guild_rank): (String, String) = env
        .eval(
            r#"
            A_Admin.SetGuildInfo("Some Guild", "Guild Master", 42)
            local name, rank = GetGuildInfo("player")
            return name, rank
            "#,
        )
        .unwrap();
    assert_eq!(guild_name, "Some Guild");
    assert_eq!(guild_rank, "Guild Master");
}

// ============================================================================
// ClearGuild
// ============================================================================

#[test]
fn test_clear_guild_is_in_guild_returns_false() {
    let env = env();
    let in_guild: bool = env
        .eval(
            r#"
            A_Admin.SetGuildInfo("Epic Guild", "Officer", 150)
            A_Admin.ClearGuild()
            return IsInGuild()
            "#,
        )
        .unwrap();
    assert!(!in_guild);
}

#[test]
#[cfg(feature = "client-wrath")]
fn test_clear_guild_c_guild_is_in_guild_returns_false() {
    let env = env();
    let in_guild: bool = env
        .eval(
            r#"
            A_Admin.SetGuildInfo("Epic Guild", "Officer", 150)
            A_Admin.ClearGuild()
            return C_Guild.IsInGuild()
            "#,
        )
        .unwrap();
    assert!(!in_guild);
}

#[test]
fn test_in_guild_by_default() {
    let env = env();
    let in_guild: bool = env.eval("return IsInGuild()").unwrap();
    assert_eq!(in_guild, cfg!(not(feature = "client-wrath")));
}

#[test]
fn test_default_guild_name() {
    let env = env_with_guild();
    let name: String = env.eval("return (GetGuildInfo('player'))").unwrap();
    assert_eq!(name, "Heroes of Azeroth");
}

#[test]
#[cfg(feature = "client-wrath")]
fn test_legacy_get_guild_info_matches_c_guild() {
    let env = env_with_guild();
    let (legacy_name, c_name): (String, String) = env
        .eval(
            r#"
            return (GetGuildInfo("player")), (C_Guild.GetGuildInfo("player"))
            "#,
        )
        .unwrap();
    assert_eq!(legacy_name, "Heroes of Azeroth");
    assert_eq!(legacy_name, c_name);
}

// ============================================================================
// GuildQuit
// ============================================================================

#[test]
#[cfg(not(modern_retail_api))]
fn test_guild_quit_clears_guild() {
    let env = env_with_guild();
    assert!(env.eval::<bool>("return IsInGuild()").unwrap());
    env.exec("GuildQuit()").unwrap();
    assert!(!env.eval::<bool>("return IsInGuild()").unwrap());
}

#[test]
#[cfg(not(modern_retail_api))]
fn test_guild_quit_fires_event() {
    let env = env_with_guild();
    let fired: bool = env
        .eval(
            r#"
            local fired = false
            local f = CreateFrame("Frame")
            f:RegisterEvent("PLAYER_GUILD_UPDATE")
            f:SetScript("OnEvent", function() fired = true end)
            GuildQuit()
            return fired
            "#,
        )
        .unwrap();
    assert!(fired);
}

// ============================================================================
// C_GuildInfo.Leave
// ============================================================================

#[test]
fn leaving_the_guild_tells_which_unit_changed() {
    env_with_guild()
        .exec(
            r#"
            local updates = {}
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("PLAYER_GUILD_UPDATE")
            frame:SetScript("OnEvent", function(_, _, unit)
                table.insert(updates, tostring(unit) .. ":" .. tostring(IsInGuild()))
            end)
            C_GuildInfo.Leave()
            assert(GetNumGuildMembers() == 0 and C_Club.GetGuildClubId() == nil)
            A_Admin.JoinGuild("Test Guild", "Officer", 42)
            A_Admin.LeaveGuild()
            A_Admin.LeaveGuild() -- without a guild nothing changes
            local seen = table.concat(updates, " ")
            assert(seen == "player:false player:true player:false", seen)
            "#,
        )
        .unwrap();
}

// ============================================================================
// A_Admin.JoinGuild
// ============================================================================

#[test]
fn test_join_guild_sets_info_and_fires_event() {
    let env = env();
    env.exec("A_Admin.LeaveGuild()").unwrap(); // start fresh
    let (name, fired): (String, bool) = env
        .eval(
            r#"
            local fired = false
            local f = CreateFrame("Frame")
            f:RegisterEvent("PLAYER_GUILD_UPDATE")
            f:SetScript("OnEvent", function() fired = true end)
            A_Admin.JoinGuild("Test Guild", "Officer", 42)
            return (GetGuildInfo("player")), fired
            "#,
        )
        .unwrap();
    assert_eq!(name, "Test Guild");
    assert!(fired);
}

#[test]
fn a_joined_guild_has_the_player_as_member() {
    let env = env_with_guild();
    env.exec(
        r#"
        if C_Club and C_Club.GetGuildClubId then C_Club.GetGuildClubId() end
        A_Admin.LeaveGuild()
        A_Admin.JoinGuild("Test Guild", "Member", 42)
        local name, rank = GetGuildRosterInfo(1)
        assert(name and Ambiguate(name, "none") == UnitName("player"), tostring(name))
        assert(GetGuildRosterInfo(2) == nil, "the roster of the old guild is gone")
        assert(GetNumGuildMembers() == 1, "the count of the roster rows")
        local club = C_Club and C_Club.GetGuildClubId and C_Club.GetGuildClubId()
        if club then
            local own = C_Club.GetMemberInfoForSelf(club)
            assert(own and own.isSelf, "the player is a member of the club")
            -- The members of 3.3.5 have no display fields.
            local wrath = select(4, GetBuildInfo()) == 30300
            assert(own.guildRank == (not wrath and "Member" or nil), tostring(own.guildRank))
        end
        "#,
    )
    .unwrap();
}

// ============================================================================
// A_Admin.LeaveGuild
// ============================================================================

#[test]
fn test_leave_guild_clears_and_fires_event() {
    let env = env_with_guild();
    let (in_guild, fired): (bool, bool) = env
        .eval(
            r#"
            local fired = false
            local f = CreateFrame("Frame")
            f:RegisterEvent("PLAYER_GUILD_UPDATE")
            f:SetScript("OnEvent", function() fired = true end)
            A_Admin.LeaveGuild()
            return IsInGuild(), fired
            "#,
        )
        .unwrap();
    assert!(!in_guild);
    assert!(fired);
}

// ============================================================================
// GuildControlGetNumRanks
// ============================================================================

#[test]
fn test_guild_control_get_num_ranks_returns_zero_when_not_in_guild() {
    let env = env();
    env.exec("A_Admin.ClearGuild()").unwrap();
    let ranks: i32 = env.eval("return GuildControlGetNumRanks()").unwrap();
    assert_eq!(ranks, 0);
}

#[test]
fn test_guild_control_set_rank_does_not_error() {
    let env = env();
    env.eval::<()>("GuildControlSetRank(1)").unwrap();
}

// ============================================================================
// GetGuildFactionGroup
// ============================================================================

/// `ChrRaces.FactionID` -> `FactionTemplate.FactionGroup` of each client: Alliance 3, Horde 5,
/// Pandaren 1. Forever has no template row for the Blood Elf and the Pandaren, Era no such races.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn guild_faction_group_follows_the_race_rows_of_the_client() {
    let env = env();
    let has_later_races = !cfg!(any(feature = "client-wowforever", vanilla_client_api));
    let later = |group: i32| if has_later_races { group } else { -1 };
    // Race index, group. Index 8 is the Blood Elf (race ID 10), 12 the Pandaren (24).
    let cases = [
        (0, 1),
        (1, 0),
        (7, 0),
        (8, later(0)),
        (12, later(0)),
        (99, -1),
    ];
    for (race_index, expected) in cases {
        env.exec(&format!("A_Admin.SetPlayerRace({race_index})"))
            .unwrap();
        let group: i32 = env.eval("return GetGuildFactionGroup()").unwrap();
        assert_eq!(group, expected, "race index {race_index}");
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-mists"))]
#[test]
fn guild_faction_group_of_a_pandaren_follows_the_joined_faction() {
    let env = env();
    for (choice, expected) in [(1, 0), (2, 1)] {
        env.exec(&format!(
            "A_Admin.SetPlayerRace(12) NeutralPlayerSelectFaction({choice})"
        ))
        .unwrap();
        let group: i32 = env.eval("return GetGuildFactionGroup()").unwrap();
        assert_eq!(group, expected, "choice {choice}");
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn get_guild_faction_group_uses_flag_priority_and_missing_rows() {
    let env = env();
    env.exec(
        r#"
        local cases = {
            { 1, 2, 1 },
            { 2, 4, 0 },
            { 3, 1, 0 },
            { 4, 0, -1 },
            { 5, 6, 0 },
        }
        for _, case in ipairs(cases) do
            A_Admin.SetGuildFactionGroupFlags(case[1], case[2])
            A_Admin.SetPlayerRace(case[1] - 1)
            assert(GetGuildFactionGroup() == case[3])
        end
        A_Admin.SetPlayerRace(99)
        assert(GetGuildFactionGroup() == -1)
        A_Admin.SetGuildFactionGroupFlags(1, 2)
        A_Admin.SetPlayerRace(0)
        A_Admin.SetGuildInfo("Test Guild", "Member", 10)
        assert(GetGuildFactionGroup() == 1)
        A_Admin.ClearGuild()
        assert(GetGuildFactionGroup() == 1)
        "#,
    )
    .expect("guild faction group must follow group-flag priority");
}

#[cfg(feature = "client-retail")]
#[test]
fn get_guild_faction_group_returns_no_values_without_player_object() {
    let env = env();
    env.state().borrow_mut().player.present = false;
    let count: i32 = env
        .eval("return select('#', GetGuildFactionGroup())")
        .unwrap();
    assert_eq!(count, 0);
}

// ============================================================================
// GetGroupMemberCounts
// ============================================================================

// PartyUtil.lua:108-112 consumes counts including unassigned members as damage.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_get_group_member_counts_excludes_solo_player() {
    let env = env();
    let total: i32 = env
        .eval(
            r#"
            local c = GetGroupMemberCounts()
            return c.TANK + c.HEALER + c.DAMAGER + c.NOROLE
            "#,
        )
        .unwrap();
    assert_eq!(total, 0);
}

// ============================================================================
// UnitGroupRolesAssigned
// ============================================================================

#[test]
fn test_unit_group_roles_assigned_returns_none() {
    let env = env();
    let role: String = env
        .eval(r#"return UnitGroupRolesAssigned("player")"#)
        .unwrap();
    assert_eq!(role, "NONE");
    env.exec(
        r#"
        for _, unit in ipairs({"player", "party1", "nonexistent"}) do
            assert(select('#', UnitGroupRolesAssigned(unit)) == 1)
            assert(UnitGroupRolesAssigned(unit) == "NONE")
            assert(select('#', UnitGroupRolesAssignedEnum(unit)) == 1)
            assert(UnitGroupRolesAssignedEnum(unit) == -1)
        end
        assert(UnitGroupRolesAssigned(nil) == "NONE")
        assert(UnitGroupRolesAssignedEnum(nil) == -1)
        assert(not pcall(UnitGroupRolesAssigned, {}))
        assert(not pcall(UnitGroupRolesAssignedEnum, {}))
        "#,
    )
    .unwrap();
}

// ============================================================================
// GetDungeonDifficultyID
// ============================================================================

#[test]
fn test_get_dungeon_difficulty_id_returns_normal() {
    let env = env();
    let getter = if cfg!(feature = "client-wrath") {
        "GetDungeonDifficulty"
    } else {
        "GetDungeonDifficultyID"
    };
    let diff: i32 = env.eval(&format!("return {getter}()")).unwrap();
    assert_eq!(diff, 1);
}

// ============================================================================
// RequestGuildChallengeInfo
// ============================================================================

#[test]
fn test_request_guild_challenge_info_does_not_error() {
    let env = env();
    env.eval::<()>("RequestGuildChallengeInfo()").unwrap();
}

// ============================================================================
// StoreSecureReference
// ============================================================================

#[test]
#[cfg(not(feature = "client-wrath"))]
fn store_secure_reference_publishes_no_global_and_rejects_a_bad_name() {
    let env = env();
    env.exec(
        r#"
        assert(select('#', StoreSecureReference('SomeReference', CreateFrame('Frame'))) == 0)
        assert(rawget(_G, 'SomeReference') == nil)
        local ok, message = pcall(StoreSecureReference, {}, CreateFrame('Frame'))
        assert(not ok and message:find('Usage: StoreSecureReference("name", obj)', 1, true))
        "#,
    )
    .unwrap();
}

// ============================================================================
// GetLFGInfoServer
// ============================================================================

#[test]
fn test_get_lfg_info_server_returns_not_queued() {
    let env = env();
    let (in_party, joined, queued): (bool, bool, bool) =
        env.eval(r#"return GetLFGInfoServer(1, 0)"#).unwrap();
    assert!(!in_party);
    assert!(!joined);
    assert!(!queued);
}

// ============================================================================
// GetAvailableLocaleInfo
// ============================================================================

#[test]
fn test_get_available_locale_info_returns_enus() {
    let env = env();
    let name: String = env
        .eval("return GetAvailableLocaleInfo()[1].localeName")
        .unwrap();
    assert_eq!(name, "enUS");
}

#[test]
fn test_get_available_locale_info_returns_locale_id() {
    let env = env();
    let id: i32 = env
        .eval("return GetAvailableLocaleInfo()[1].localeId")
        .unwrap();
    assert_eq!(id, 1);
}

// ============================================================================
// Startup Surface Parity
// ============================================================================

#[test]
fn test_c_addon_profiler_check_for_performance_message_is_callable() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_AddOnProfiler.CheckForPerformanceMessage() == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_get_repair_all_cost_returns_zero_and_false() {
    let env = env();
    let (cost, can_repair): (i32, bool) = env.eval("return GetRepairAllCost()").unwrap();
    assert_eq!(cost, 0);
    assert!(!can_repair);
}

#[cfg(modern_retail_api)]
#[test]
fn test_c_ping_get_default_ping_options_returns_empty_table() {
    let env = env();
    let count: i32 = env
        .eval("local options = C_Ping.GetDefaultPingOptions(); return #options")
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn test_ready_check_globals_report_no_active_check() {
    let env = env();
    let (status_is_nil, time_left): (bool, i32) = env
        .eval(
            r#"
            return GetReadyCheckStatus("player") == nil,
                   GetReadyCheckTimeLeft()
            "#,
        )
        .unwrap();
    assert!(status_is_nil);
    assert_eq!(time_left, 0);
}

#[test]
fn test_unit_has_incoming_resurrection_returns_false() {
    let env = env();
    let has_resurrection: bool = env
        .eval(r#"return UnitHasIncomingResurrection("player")"#)
        .unwrap();
    assert!(!has_resurrection);
}

/// The micro button and the talent window of a low player read the answer and its reason.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_talent_windows_open_from_a_player_level() {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    const READ: &str = "
        local talents, reason = C_SpecializationInfo.CanPlayerUseTalentUI()
        return talents, reason, (C_SpecializationInfo.CanPlayerUseTalentSpecUI())";
    let env = env();
    let read = |level| -> (bool, String, bool) {
        env.state().borrow_mut().player.level = level;
        env.eval(READ).unwrap()
    };
    let open = (true, String::new(), true);
    let late = "This feature becomes available at level 10.".to_string();
    let (below, between) = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => ((false, late, false), open.clone()),
        ClientProfile::Mists => {
            let reason = || "LEVEL_TOO_LOW".to_string();
            ((false, reason(), false), (false, reason(), true))
        }
        _ => (open.clone(), open.clone()),
    };
    assert_eq!((read(9), read(10), read(15)), (below, between, open));
}
