#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn startup() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env
}

#[test]
fn gossip_rows_open_quest_details_for_distinct_offers() {
    startup().exec(GOSSIP_OFFERS).unwrap();
}

const GOSSIP_OFFERS: &str = r#"
    local function find(frame, questID)
        if frame:GetObjectType() == 'Button' and frame:GetID() == questID
            and frame:IsVisible() and frame.OnClick then return frame end
        for _, child in ipairs({frame:GetChildren()}) do
            local row = find(child, questID)
            if row then return row end
        end
    end
    for _, offer in ipairs({{80002, 'Supply Run'}, {81142, 'Collect the records'}}) do
        A_Admin.OpenQuestNpc(offer[1], offer[2])
        assert(not QuestFrame:IsVisible())
        assert(find(GossipFrame, offer[1]), 'original available quest row'):Click()
        assert(QuestFrameDetailPanel:IsVisible(), 'selected offer must open quest details')
        assert(QuestInfoTitleHeader:GetText() == offer[2], 'details must show the selected title')
        HideUIPanel(QuestFrame)
    end
    A_Admin.SetQuestOfferClassification(81143, '{"fromAdventureMap":true}')
    A_Admin.OpenQuestNpc(81143,'Map assignment')
    assert(find(GossipFrame, 81143), 'original map-assigned quest row'):Click()
    assert(not QuestFrameDetailPanel:IsVisible(), 'map offers use the alternate path')
"#;

#[test]
fn reward_panel_shows_supplied_item_rows() {
    startup().exec(QUEST_REWARDS).unwrap();
}

const QUEST_REWARDS: &str = r#"
    A_Admin.OpenMultiQuestNpc()
    A_Admin.SetQuestLogRewardItems(80001, {
        {name='Copper Bar', texture='Interface\\Icons\\INV_Ingot_02', count=8, quality=1, isUsable=true, itemID=2840},
        {name='Hearthstone', texture='Interface\\Icons\\INV_Misc_Rune_01', count=2, quality=1, isUsable=true, itemID=6948},
    })
    SelectActiveQuest(1)
    assert(QuestFrameRewardPanel:IsVisible())
    local rewards = QuestInfoFrame.rewardsFrame.RewardButtons
    assert(rewards[1]:IsVisible() and rewards[1].Name:GetText() == 'Copper Bar')
    assert(rewards[2]:IsVisible() and rewards[2].Name:GetText() == 'Hearthstone')
"#;

#[test]
fn inspect_level_line_tracks_successive_target_levels() {
    startup()
        .exec(
            r#"
            for _, target in ipairs({{'Jaina',18,8}, {'Uther',43,2}}) do
                A_Admin.SetTarget(target[1],target[2],target[3],false)
                InspectUnit('target')
                A_Admin.FireEvent('INSPECT_READY',UnitGUID('target'))
                assert(InspectLevelText:IsVisible())
                assert(InspectLevelText:GetText():find(tostring(target[2]),1,true), 'inspect level line')
                HideUIPanel(InspectFrame)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn direct_trade_title_shows_each_targets_name() {
    startup()
        .exec(
            r#"
            for _, name in ipairs({'Audit Trader', 'Second Trader'}) do
                A_Admin.SetTarget(name,20,1,false)
                InitiateTrade('target')
                A_Admin.FireEvent('TRADE_SHOW')
                assert(TradeFrame:IsVisible())
                assert(TradeFrameRecipientNameText:GetText() == name, 'trade recipient name')
                TradeFrameCancelButton:Click()
                A_Admin.FireEvent('TRADE_CLOSED')
            end
            "#,
        )
        .unwrap();
}

#[test]
fn gamepad_action_bar_follows_both_admin_input_transitions() {
    startup()
        .exec(
            r#"
            A_Admin.SetManualClock(100)
            C_CVar.SetCVar('GamePadEnable','1')
            A_Admin.SetUsingGamepad(false)
            assert(MainActionBar:IsVisible() and not GamepadMainActionBarFrame:IsVisible())
            A_Admin.SetUsingGamepad(true)
            A_Admin.AdvanceTime(.25)
            assert(GamepadMainActionBarFrame:IsVisible() and not MainActionBar:IsVisible())
            A_Admin.SetUsingGamepad(false)
            A_Admin.AdvanceTime(.25)
            assert(MainActionBar:IsVisible() and not GamepadMainActionBarFrame:IsVisible())
            "#,
        )
        .unwrap();
}
