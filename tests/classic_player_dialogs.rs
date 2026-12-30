//! Quest spell rewards, the group icon, the wand line, the summon, death and tabard windows at the original
//! windows of Mists, Era and Anniversary.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::c_api::quest_reward_spells::QuestRewardSpellInfo;
use wow_ui_sim::lua_api::WowLuaEnv;

const QUEST: u32 = 60;
const SPELL: u32 = 990_001;

fn assert_no_lua_errors(env: &WowLuaEnv) {
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

fn supply_spell_reward(env: &WowLuaEnv) {
    let info = QuestRewardSpellInfo {
        texture: 132261,
        name: "Supplied lesson".into(),
        is_trade_skill: false,
        garrison_follower_id: None,
        is_spell_learned: true,
        hide_spell_learn_text: false,
        is_boost_spell: false,
        generic_unlock: false,
        reward_type: 0,
    };
    let mut sim = env.state().borrow_mut();
    sim.quest_reward_spell_cache.insert(QUEST, vec![SPELL]);
    sim.quest_reward_spell_info.insert((QUEST, SPELL), info);
}

/// The player frame changes to the vehicle and back.
#[test]
fn the_player_frame_shows_the_vehicle() {
    let env = classic_env();
    env.exec("assert(UnitVehicleSkinType('player') == nil)")
        .unwrap();
    env.state().borrow_mut().player.has_vehicle_ui = true;
    env.exec(
        r#"
        local handler = PlayerFrame:GetScript('OnEvent')
        handler(PlayerFrame, 'UNIT_ENTERED_VEHICLE', 'player')
        assert(PlayerFrame.state == 'vehicle' and PlayerFrameVehicleTexture:IsShown())
        assert(not PlayerFrameTexture:IsShown() and ComboFrame.unit == 'vehicle')
        VehicleExit()
        handler(PlayerFrame, 'UNIT_EXITED_VEHICLE', 'player')
        assert(PlayerFrame.state == 'player' and PlayerFrameTexture:IsShown())
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn a_quest_offer_shows_its_spell_reward() {
    let env = classic_env();
    supply_spell_reward(&env);
    env.exec(
        r#"
        assert(C_QuestInfoSystem.HasQuestRewardSpells(60))
        assert(not C_QuestInfoSystem.HasQuestRewardSpells(61))
        A_Admin.OpenQuestNpc(60, 'Kobold Candles')
        C_GossipInfo.SelectAvailableQuest(60)
        assert(QuestFrameDetailPanel:IsVisible() and GetQuestID() == 60)
        local names = {}
        for row in QuestInfoRewardsFrame.spellRewardPool:EnumerateActive() do
            assert(row:IsVisible(), 'the reward row is visible')
            table.insert(names, row.Name:GetText())
        end
        assert(#names == 1 and names[1] == 'Supplied lesson', table.concat(names, ','))
        local header
        for text in QuestInfoRewardsFrame.spellHeaderPool:EnumerateActive() do
            header = text:GetText()
        end
        assert(header == REWARD_SPELL, tostring(header))
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

fn show_summon(env: &WowLuaEnv) {
    {
        let mut sim = env.state().borrow_mut();
        let request = &mut sim.summon_request;
        request.active = true;
        request.time_left_seconds = 120;
        request.target_name = "Arlen".into();
        request.area_name = "Westfall".into();
        request.response = None;
    }
    // The decline button is locked for half a second.
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        A_Admin.FireEvent('CONFIRM_SUMMON', Enum.SummonReason.Spell, false)
        for _ = 1, 4 do A_Admin.AdvanceTime(.3) end
        local dialog = assert(StaticPopup_FindVisible('CONFIRM_SUMMON'), 'the summon dialog opens')
        local text = dialog:GetTextFontString():GetText()
        assert(text == CONFIRM_SUMMON:format('Arlen', 'Westfall', 2, MINUTES):gsub('|4(.-):(.-);', '%2'), text)
        assert(dialog:GetButton1():IsEnabled() and dialog:GetButton2():IsEnabled())
        "#,
    )
    .unwrap();
}

#[test]
fn the_summon_dialog_accepts_and_declines_the_request() {
    for (button, accepted) in [(1, true), (2, false)] {
        let env = classic_env();
        show_summon(&env);
        env.exec(&format!(
            "StaticPopup_FindVisible('CONFIRM_SUMMON'):GetButton{button}():Click()
             assert(not StaticPopup_FindVisible('CONFIRM_SUMMON'))
             assert(C_SummonInfo.GetSummonConfirmSummoner() == nil)
             assert(C_SummonInfo.GetSummonConfirmTimeLeft() == 0)"
        ))
        .unwrap();
        assert_eq!(env.state().borrow().summon_request.response, Some(accepted));
        assert_no_lua_errors(&env);
    }
}

#[test]
fn the_death_dialog_revives_only_with_a_usable_option() {
    let env = classic_env();
    env.exec(include_str!("fixtures/visible_ui_self_resurrect.lua"))
        .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn a_released_player_comes_back_at_the_corpse() {
    let env = classic_env();
    env.exec(include_str!("fixtures/classic_death_release.lua"))
        .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn a_ghost_comes_back_at_the_spirit_healer() {
    let env = classic_env();
    env.exec(include_str!("fixtures/classic_spirit_healer.lua"))
        .unwrap();
    env.process_timers().unwrap();
    env.exec("assert(UnghostCount == 3, 'each revival ends the ghost form')")
        .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn a_ghost_accepts_a_resurrect_offer() {
    let env = classic_env();
    env.exec(include_str!("fixtures/classic_resurrect_offer.lua"))
        .unwrap();
    assert_no_lua_errors(&env);
}

const SHOW_DEATH: &str = r#"
A_Admin.SetManualClock(100)
A_Admin.SetPlayerHealth(0, 650)
A_Admin.SetReleaseTimeRemaining(360)
A_Admin.FireEvent('PLAYER_DEAD')
A_Admin.AdvanceTime(.2)
"#;

#[test]
fn an_encounter_can_block_the_release_and_offer_a_second_option() {
    let env = classic_env();
    {
        let mut sim = env.state().borrow_mut();
        sim.encounter_policy.limiting_resurrections = true;
        sim.encounter_policy.suppressing_release = true;
    }
    env.exec(
        "A_Admin.AddSelfResurrectOption('Soulstone', Enum.SelfResurrectOptionType.Spell, 20707, true, false, 1)
         A_Admin.AddSelfResurrectOption('Reincarnation', Enum.SelfResurrectOptionType.Spell, 20608, true, true, 2)",
    )
    .unwrap();
    env.exec(SHOW_DEATH).unwrap();
    env.exec(
        r#"
        local dialog = assert(StaticPopup_FindVisible('DEATH'), 'the death dialog opens')
        assert(not dialog:GetButton1():IsEnabled(), 'the encounter blocks the release')
        assert(dialog:GetButton2():GetText() == 'Soulstone')
        assert(dialog:GetButton3():IsVisible() and dialog:GetButton3():GetText() == 'Reincarnation')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn the_relationship_of_a_guild_member_follows_the_roster() {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.JoinGuild('Heroes', 'Officer', 3)
        A_Admin.SetGuildRoster([[ [{"name":"Ally","guid":"Player-1-0A","rankIndex":2,"online":true}] ]])
        local function relationship(guid)
            return (select(3, SocialQueueUtil_GetRelationshipInfo(guid)))
        end
        assert(relationship('Player-1-0A') == 'guild')
        assert(relationship('Player-1-0B') == nil, 'not in the roster')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn the_leave_dialog_names_the_arena() {
    let env = classic_env();
    env.exec(
        r#"
        assert(not ShouldShowArenaParty())
        StaticPopup_Show('CONFIRM_LEAVE_BATTLEFIELD')
        local leave = assert(StaticPopup_FindVisible('CONFIRM_LEAVE_BATTLEFIELD'))
        assert(leave:GetTextFontString():GetText() == CONFIRM_LEAVE_BATTLEFIELD)
        StaticPopup_Hide('CONFIRM_LEAVE_BATTLEFIELD')
        A_Admin.SetBattlefieldArena(true, false)
        assert(ShouldShowArenaParty())
        StaticPopup_Show('CONFIRM_LEAVE_BATTLEFIELD')
        leave = assert(StaticPopup_FindVisible('CONFIRM_LEAVE_BATTLEFIELD'))
        assert(leave:GetTextFontString():GetText() == CONFIRM_LEAVE_ARENA)
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn the_tabard_designer_opens_its_window_and_changes_the_emblem() {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.SetTabardVendorScenario(true, false, 134400, 134414, 134414, 134400)
        A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.GuildTabardVendor)
        assert(TabardFrame:IsVisible() and TabardModel:IsVisible())
        assert(TabardModel:IsGuildTabard() and GetTabardCreationCost() == 100000)
        assert(not TabardFrameAcceptButton:IsEnabled())
        local function shows(upper, lower)
            return TabardFrameEmblemTopLeft:GetTexture() == upper
                and TabardFrameEmblemBottomLeft:GetTexture() == lower
        end
        assert(shows(134400, 134414))
        TabardCustomization_Right(1)
        assert(shows(134414, 134400))
        TabardCustomization_Left(1)
        assert(shows(134400, 134414))
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn the_tabard_window_opens_without_a_supplied_vendor() {
    let env = classic_env();
    env.exec("TabardFrame_Open() assert(TabardFrame:IsVisible())")
        .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn the_group_icon_of_the_player_frame_lists_the_home_group() {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.SetPartySize(2)
        A_Admin.SetPartyMember(1, 'Thrynn', 1, 20)
        A_Admin.SetPartyMember(2, 'Branna', 2, 20)
        PlayerFrameMultiGroupframe_OnEnter(PlayerFrame)
        assert(#PlayerFrame.homePlayers == 2 and PlayerFrame.homePlayers[2] == 'Branna')
        assert(GameTooltip:IsShown())
        local names = PlayerFrame.homePlayers
        A_Admin.SetPartySize(1)
        assert(GetHomePartyInfo(names) == names and #names == 1)
    "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn the_character_panel_knows_an_equipped_wand() {
    let slot = if cfg!(feature = "client-mists") {
        16
    } else {
        18
    };
    let env = classic_env();
    env.exec(&format!(
        r#"
        assert(not HasWandEquipped())
        A_Admin.EquipItem({slot}, 5210)
        assert(HasWandEquipped())
        ToggleCharacter('PaperDollFrame')
        A_Admin.EquipItem({slot}, 19019)
        assert(not HasWandEquipped())
        "#
    ))
    .unwrap();
    assert_no_lua_errors(&env);
}
