#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]
//! Original consumers: SlashCommands.lua (/follow), ZoneText.lua AutoFollowStatus, GuildInviteFrame and the DEATH /
//! RESURRECT dialogs of Blizzard_StaticPopup_Game.

use crate::common::blizzard_addon_harness as harness;
use wow_ui_sim::lua_api::WowLuaEnv;

const FOLLOW_AND_DISMOUNT: &str = r#"
    A_Admin.SetPartySize(2)
    local leader = UnitName("party1")
    local begins, ends, displays = {}, 0, 0
    local watcher = CreateFrame("Frame")
    watcher:RegisterEvent("AUTOFOLLOW_BEGIN")
    watcher:RegisterEvent("AUTOFOLLOW_END")
    watcher:RegisterEvent("PLAYER_MOUNT_DISPLAY_CHANGED")
    watcher:SetScript("OnEvent", function(_, event, name)
        if event == "AUTOFOLLOW_BEGIN" then begins[#begins + 1] = name
        elseif event == "AUTOFOLLOW_END" then ends = ends + 1
        else displays = displays + 1 end
    end)
    local follow = SlashCmdList[SLASH_COMMAND.FOLLOW]
    follow("party1")
    assert(begins[1] == leader and AutoFollowStatus:IsShown())
    assert(AutoFollowStatusText:GetText() == AUTOFOLLOWSTART:format(leader))
    A_Admin.EndAutoFollow()
    assert(ends == 1 and AutoFollowStatusText:GetText() == AUTOFOLLOWSTOP:format(leader))
    A_Admin.EndAutoFollow()
    assert(ends == 1, "no follow to end")
    follow("nobody")
    follow("player")
    assert(#begins == 1, "unknown names and the player follow nobody")
    follow(leader:upper())
    FollowUnit(leader:upper(), true)
    assert(#begins == 2 and begins[2] == leader, "names match case-insensitively unless exact")

    A_Admin.SetMounted(true)
    assert(IsMounted() and displays == 1)
    Dismount()
    assert(not IsMounted() and displays == 2)
    Dismount()
    assert(displays == 2, "dismounting on foot changes nothing")
    return true
"#;

const SHEATH_AND_RAID_OPTION: &str = r#"
    assert(GetSheathState() == 1, "weapons start sheathed")
    ToggleSheath()
    assert(GetSheathState() == 2)
    ToggleSheath()
    assert(GetSheathState() == 1)
    assert(GetAllowLowLevelRaid() == false)
    SetAllowLowLevelRaid(true)
    assert(GetAllowLowLevelRaid() == true)
    SetAllowLowLevelRaid()
    assert(GetAllowLowLevelRaid() == false, "documented default is false")
    assert(not pcall(SetAllowLowLevelRaid, 1))
    return true
"#;

const GUILD_INVITE: &str = r#"
    A_Admin.SetManualClock(5)
    A_Admin.ClearGuild()
    local function offer(guild, rank, members)
        A_Admin.OfferGuildInvite({ inviter = "Thrall", guildName = guild,
            guildAchievementPoints = 1250, oldGuildName = "", isNewGuild = false,
            rankName = rank, numMembers = members })
    end
    offer("Horde Heroes", "Initiate", 42)
    assert(GuildInviteFrame:IsShown() and GuildInviteFrameGuildName:GetText() == "Horde Heroes")
    assert(GuildInviteFrameInviterName:GetText() == "Thrall")
    GuildInviteFrameJoinButton:Click()
    local name, rank = GetGuildInfo("player")
    assert(not GuildInviteFrame:IsShown() and name == "Horde Heroes" and rank == "Initiate")
    A_Admin.LeaveGuild()
    offer("Alliance Aces", "Recruit", 7)
    GuildInviteFrameDeclineButton:Click()
    AcceptGuild()
    assert(not IsInGuild(), "declining withdraws the invite")
    offer("Slow Guild", "Member", 3)
    A_Admin.AdvanceTime(61)
    assert(not GuildInviteFrame:IsShown())
    AcceptGuild()
    assert(not IsInGuild(), "the frame timeout declines")
    SetAutoDeclineGuildInvites(true)
    offer("Ignored", "Member", 3)
    assert(not GuildInviteFrame:IsShown())
    AcceptGuild()
    assert(not IsInGuild(), "auto-decline refuses the invite")
    assert(not pcall(A_Admin.OfferGuildInvite, { inviter = "x" }))
    return true
"#;

const DEATH_DIALOG_CONTROL: &str = r#"
    A_Admin.SetManualClock(5)
    A_Admin.SetPlayerHealth(0, 100)
    A_Admin.SetReleaseTimeRemaining(360)
    StaticPopup_Show("DEATH")
    local death = StaticPopup_FindVisible("DEATH")
    local release = death:GetButton1()
    A_Admin.SetFalling(true)
    A_Admin.AdvanceTime(0.1)
    assert(not release:IsEnabled(), "falling in bounds blocks release")
    A_Admin.SetOutOfBounds(true)
    A_Admin.AdvanceTime(0.1)
    assert(release:IsEnabled() and IsOutOfBounds(), "falling out of bounds allows release")

    assert(not pcall(A_Admin.SetOutOfBounds, 1) and not pcall(A_Admin.SetControllingUnit, "yes"))
    A_Admin.SetControllingUnit(true)
    assert(UnitIsControlling("player") and not UnitIsControlling("party1"))
    A_Admin.OfferResurrect({ offerer = "Healer", hasSickness = true, hasTimer = true })
    A_Admin.AdvanceTime(1.5)
    StaticPopup_FindVisible("RESURRECT"):GetButton2():Click()
    assert(StaticPopup_FindVisible("DEATH") == nil, "a controlling player gets no DEATH dialog")
    A_Admin.SetControllingUnit(false)
    A_Admin.OfferResurrect({ offerer = "Healer", hasSickness = true, hasTimer = true })
    A_Admin.AdvanceTime(1.5)
    StaticPopup_FindVisible("RESURRECT"):GetButton2():Click()
    assert(StaticPopup_FindVisible("DEATH"), "declining while dead reopens DEATH")
    return true
"#;

fn run(addons: &[&str], script: &str) {
    harness::with_blizzard_addon_startup_shape(addons, &[], |env, _| {
        let result: bool = env.eval(script).expect("original consumers run");
        assert!(result);
    });
}

#[test]
fn follow_slash_command_and_dismount_drive_follow_status_and_mount_events() {
    run(
        &["Blizzard_FrameXML", "Blizzard_ChatFrameBase"],
        FOLLOW_AND_DISMOUNT,
    );
}

#[test]
fn sheath_toggle_and_low_level_raid_option_follow_calls() {
    run(&["Blizzard_FrameXML"], SHEATH_AND_RAID_OPTION);
}

#[test]
fn guild_invite_frame_accepts_declines_and_times_out() {
    run(&["Blizzard_FrameXML"], GUILD_INVITE);
}

/// Forever's GuildInviteFrame shows the invite's guild points only while guild
/// achievements are enabled.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_guild_invite_points_follow_guild_achievements_enabled() {
    run(
        &["Blizzard_FrameXML"],
        r#"
        local function offer(points)
            A_Admin.OfferGuildInvite({ inviter = "Arthas", guildName = "Knights",
                guildAchievementPoints = points, oldGuildName = "", isNewGuild = false,
                rankName = "Squire", numMembers = 9 })
        end
        assert(C_AchievementInfo.AreGuildAchievementsEnabled() == true, "enabled by default")
        offer(1250)
        local points = GuildInviteFrame.Points
        assert(GuildInviteFrame:IsShown(), "invite shown")
        assert(points:IsShown(), "points shown")
        assert(points.Text:GetText() == "1250", tostring(points.Text:GetText()))
        GuildInviteFrameDeclineButton:Click()
        A_Admin.SetGuildAchievementsEnabled(false)
        assert(C_AchievementInfo.AreGuildAchievementsEnabled() == false)
        offer(800)
        assert(GuildInviteFrame:IsShown(), "second invite shown")
        assert(not points:IsShown(), "points hidden")
        assert(not pcall(A_Admin.SetGuildAchievementsEnabled, "yes"))
        return true
    "#,
    );
}

#[test]
fn guild_achievements_enabled_follows_host_input() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        assert(C_AchievementInfo.AreGuildAchievementsEnabled() == true)
        A_Admin.SetGuildAchievementsEnabled(false)
        assert(C_AchievementInfo.AreGuildAchievementsEnabled() == false)
        A_Admin.SetGuildAchievementsEnabled(true)
        assert(C_AchievementInfo.AreGuildAchievementsEnabled() == true)
    "#,
        )
        .unwrap();
}

#[test]
fn death_dialog_reads_out_of_bounds_and_unit_control() {
    run(
        &["Blizzard_Game", "Blizzard_StaticPopup_Game"],
        DEATH_DIALOG_CONTROL,
    );
}

#[test]
fn percent_health_from_guid_tracks_visible_units() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetPartySize(2)
        A_Admin.SetPartyMemberHealth(1, 30, 120)
        A_Admin.SetPlayerHealth(50, 200)
        assert(UnitPercentHealthFromGUID(UnitGUID("party1")) == 0.25)
        assert(UnitPercentHealthFromGUID(UnitGUID("player")) == 0.25 * 1)
        A_Admin.SetPartyMemberHealth(1, 120, 120)
        assert(UnitPercentHealthFromGUID(UnitGUID("party1")) == 1)
        assert(UnitPercentHealthFromGUID("Player-0-00000000") == nil)
    "#,
        )
        .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_alert_builds_current_lfg_completion_reward() {
    run(&["Blizzard_FrameXML"], LFG_COMPLETION_REWARD);
}

#[cfg(feature = "client-retail")]
const LFG_COMPLETION_REWARD: &str = r#"
    for _, case in ipairs({{3, 134400, 4000, 27, 25, 'item:6948'}, {5, 134414, 9000, 53, 39, 'item:6948:0:0:0:0:0:0:0:0:0:0:0:0'}}) do
        local count, texture, money, xp, quantity, link = unpack(case)
        A_Admin.SetLfgCompletionReward(([[{"name":"Reward %d", "typeId":1,"subtypeId":2,"icon":%d,
          "moneyBase":%d,"moneyVar":20,"experienceBase":%d,"experienceVar":7,"numStrangers":2,
          "rewards":[{"texture":%d,"quantity":%d,"isBonus":true,"bonusQuantity":%d,
            "name":"Award","quality":1,"id":6948,"objectType":"item","link":"%s"}]}]]):format(
            count, texture, money, xp, texture, quantity, count, link))
        local data = AlertFrameMixin:BuildLFGRewardData()
        assert(data.name == 'Reward '..count and data.iconTextureFile == texture)
        assert(data.moneyAmount == money + 40 and data.experienceGained == xp + 14)
        assert(data.numRewards == 1 and #data.rewards == 1)
        local reward = data.rewards[1]
        assert(reward.texturePath == texture and reward.quantity == quantity)
        assert(reward.isBonus and reward.bonusQuantity == count and reward.rewardItemLink == link)
    end
    return true
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_dungeon_score_link_uses_current_score_snapshot() {
    run(&["Blizzard_UIPanels_Game"], DUNGEON_SCORE_LINK);
}

#[cfg(feature = "client-retail")]
const DUNGEON_SCORE_LINK: &str = r#"
    for _, row in ipairs({{501, 4, 1, 1234, 1}, {503, 11, 0, 2345, 2}}) do
        local id, level, timed, score, season = unpack(row)
        A_Admin.SetMythicPlusScoreLinks(([[{"bestSeason":{"score":%d,"season":%d},
          "maps":[{"mapChallengeModeID":%d,"level":%d,"completedInTime":%d,
          "dungeonScore":100,"name":"Dungeon"}]}]]):format(score, season, id, level, timed))
        local map = DungeonScoreLinkAddDungeonsToTable()
        assert(#map == 3 and map[1] == id and map[2] == timed and map[3] == level)
        local kind, options = LinkUtil.ExtractLink(GetDungeonScoreLink(score, UnitName('player')))
        local fields = {strsplit(':', options)}
        assert(kind == 'dungeonScore')
        assert(tonumber(fields[8]) == score and tonumber(fields[9]) == season)
        assert(tonumber(fields[10]) == id and tonumber(fields[11]) == timed and tonumber(fields[12]) == level)
    end
    return true
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_battle_pet_tooltip_displays_species_ownership() {
    harness::with_blizzard_addon_startup_shape(
        &["Blizzard_FrameXML", "Blizzard_GameTooltip"],
        &[],
        |env, _| {
            let species = env
                .state()
                .borrow()
                .world
                .pets
                .iter()
                .find(|p| p.is_collected && p.quality > 0)
                .unwrap()
                .species_id;
            env.exec(&format!("A_Admin.SetPetSpeciesLimit({species}, 3)"))
                .unwrap();
            for owned in [true, false] {
                let count = change_species_ownership(env, species, owned);
                env.exec(&format!(
                    "local species, count = {species}, {count}\n{BATTLE_PET_OWNERSHIP}"
                ))
                .unwrap();
            }
        },
    );
}

#[cfg(feature = "client-retail")]
fn change_species_ownership(env: &WowLuaEnv, species: u32, owned: bool) -> usize {
    let mut sim = env.state().borrow_mut();
    let mut count = 0;
    for pet in sim
        .world
        .pets
        .iter_mut()
        .filter(|p| p.species_id == species)
    {
        pet.is_collected = owned;
        count += usize::from(owned);
    }
    count
}

#[cfg(feature = "client-retail")]
const BATTLE_PET_OWNERSHIP: &str = r#"
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetPoint('CENTER')
    BattlePetToolTip_Show(species, 5, 2, 200, 40, 30)
    assert(BattlePetTooltip:IsShown())
    assert(BattlePetTooltip.Owned:GetText() == ITEM_PET_KNOWN:format(count, 3))
"#;

/// Retail GameTooltip health bar (Forever's tooltip does not watch GUIDs).
#[cfg(feature = "client-retail")]
#[test]
fn tooltip_health_bar_watches_guid_health() {
    run(
        &["Blizzard_GameTooltip"],
        r#"
        A_Admin.SetPartySize(2)
        A_Admin.SetPartyMemberHealth(1, 45, 180)
        local bar = GameTooltip.StatusBar
        bar:SetWatch(UnitGUID("party1"))
        assert(bar:IsShown() and bar:GetValue() == 0.25)
        A_Admin.SetPartyMemberHealth(1, 90, 180)
        bar:UpdateUnitHealth()
        assert(bar:GetValue() == 0.5)
        return true
    "#,
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn original_lfg_vote_dialog_projects_proposal_and_records_vote() {
    use wow_ui_sim::lua_api::state::LfgBootProposal;
    harness::with_blizzard_addon_startup_shape(
        &["Blizzard_GroupFinder", "Blizzard_StaticPopup_Game"],
        &[],
        |env, _| {
            env.exec(LFG_BOOT_DIALOG).unwrap();
            for (name, reason, vote) in [("First", "AFK", true), ("Second", "Disconnected", false)]
            {
                env.state().borrow_mut().lfg_boot_proposal = Some(LfgBootProposal {
                    target: name.into(),
                    reason: reason.into(),
                    total_votes: 3,
                    boot_votes: 2,
                    time_left: 30.0,
                    vote: None,
                });
                env.exec(&format!("CheckLfgBootDialog('{name}', '{reason}', {vote})"))
                    .unwrap();
                assert_eq!(
                    env.state()
                        .borrow()
                        .lfg_boot_proposal
                        .as_ref()
                        .unwrap()
                        .vote,
                    Some(vote)
                );
            }
        },
    );
}

#[cfg(feature = "client-retail")]
const LFG_BOOT_DIALOG: &str = r#"
    A_Admin.SetManualClock(100)
    function CheckLfgBootDialog(name, reason, vote)
        LFDFrame_OnEvent(nil, 'LFG_BOOT_PROPOSAL_UPDATE')
        local popup = assert(StaticPopup_FindVisible('VOTE_BOOT_PLAYER'), 'vote prompt not shown')
        assert(popup.Text:GetText():find(name, 1, true) and popup.Text:GetText():find(reason, 1, true), popup.Text:GetText())
        A_Admin.AdvanceTime(4)
        assert(popup:GetButton1():IsEnabled(), 'vote accept not enabled after start delay')
        if vote then popup:GetButton1():Click() else popup:GetButton2():Click() end
        LFDFrame_OnEvent(nil, 'LFG_BOOT_PROPOSAL_UPDATE')
        assert(not StaticPopup_FindVisible('VOTE_BOOT_PLAYER'), 'vote prompt did not close')
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_scenario_completion_selects_dungeon_or_scenario_alert() {
    harness::with_blizzard_addon_startup_shape(&["Blizzard_FrameXML"], &[], |env, _| {
        env.exec(SCENARIO_ALERT_SETUP).unwrap();
        for dungeon in [false, true] {
            let mut sim = env.state().borrow_mut();
            sim.scenario.in_scenario = true;
            sim.scenario.scenario_type = if dungeon { 3 } else { 0 };
            drop(sim);
            env.exec(&format!("CheckCompletionAlert({dungeon})"))
                .unwrap();
        }
    });
}

#[cfg(feature = "client-retail")]
const SCENARIO_ALERT_SETUP: &str = r#"
    A_Admin.SetLfgCompletionReward([[{"name":"Supplied completion", "typeId":1,"subtypeId":2,"icon":134400,
        "moneyBase":0,"moneyVar":0,"experienceBase":0,"experienceVar":0,"numStrangers":0,"rewards":[]}]])
    AlertFrame:SetAlertsEnabled(false, 'scenario fixture')
    function CheckCompletionAlert(dungeon)
        local a,b = ScenarioAlertSystem:GetNumQueuedAlerts(), DungeonCompletionAlertSystem:GetNumQueuedAlerts()
        AlertFrame:OnEvent('LFG_COMPLETION_REWARD')
        assert(ScenarioAlertSystem:GetNumQueuedAlerts() == a + (dungeon and 0 or 1))
        assert(DungeonCompletionAlertSystem:GetNumQueuedAlerts() == b + (dungeon and 1 or 0))
    end
"#;
