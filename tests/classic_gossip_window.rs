//! NPC gossip at the original GossipFrame of Mists, Era and Anniversary.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::c_api::c_gossip_dialog::{GossipOptionConfirmation, GossipOptionRequest};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{GossipOption, GossipQuestRow};

const HELPERS: &str = r#"
function gossipButton(text)
    local found
    GossipFrame.GreetingPanel.ScrollBox:ForEachFrame(function(frame)
        local label = frame.GetText and frame:GetText()
        if label and label:find(text, 1, true) then found = frame end
    end)
    return assert(found, 'no gossip row: '..text)
end
"#;

fn option(id: u32, order_index: u32, name: &str) -> GossipOption {
    GossipOption {
        gossip_option_id: id,
        order_index,
        name: name.into(),
        icon: 132053,
        select_option_when_only_option: true,
        ..Default::default()
    }
}

fn quest(quest_id: u32, title: &str) -> GossipQuestRow {
    GossipQuestRow {
        quest_id,
        quest_level: 5,
        title: title.into(),
        ..Default::default()
    }
}

/// The dialog that the NPC sends, before `GOSSIP_SHOW`.
fn supply_dialog(env: &WowLuaEnv, options: Vec<GossipOption>, available: Vec<GossipQuestRow>) {
    env.exec(HELPERS).unwrap();
    let mut sim = env.state().borrow_mut();
    sim.gossip.active = true;
    sim.gossip.text = "Greetings.".into();
    sim.gossip.options = options;
    sim.gossip.available_quests = available;
}

fn selected_options(env: &WowLuaEnv) -> Vec<(u32, Option<bool>)> {
    let sim = env.state().borrow();
    let requests = &sim.gossip.option_actions.requests;
    requests
        .iter()
        .filter_map(|request| match request {
            GossipOptionRequest::Select {
                option_id,
                confirmed,
                ..
            } => Some((*option_id, *confirmed)),
            GossipOptionRequest::Refresh => None,
        })
        .collect()
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn quests_and_options_open_the_window_and_a_click_selects_the_option() {
    let env = classic_env();
    let options = vec![option(82, 9, "Archive"), option(17, 6, "Docks")];
    supply_dialog(&env, options, vec![quest(60, "Kobold Candles")]);
    env.fire_event("GOSSIP_SHOW").unwrap();
    env.exec(
        r#"
        assert(GossipFrame:IsShown(), 'the gossip window opens')
        assert(C_GossipInfo.GetNumAvailableQuests() == 1)
        assert(C_GossipInfo.GetNumActiveQuests() == 0)
        assert(GossipFrame.gossipOptions[1].name == 'Docks', 'options follow orderIndex')
        assert(gossipButton('Archive'):GetID() == 9)
        gossipButton('Docks'):Click()
        "#,
    )
    .unwrap();
    assert_eq!(selected_options(&env), [(17, None)]);
    assert_no_lua_errors(&env);
}

#[test]
fn a_sole_option_is_selected_without_a_window() {
    let env = classic_env();
    supply_dialog(&env, vec![option(82, 9, "Archive")], Vec::new());
    env.fire_event("GOSSIP_SHOW").unwrap();
    env.exec("assert(not GossipFrame:IsShown())").unwrap();
    assert_eq!(selected_options(&env), [(82, None)]);
    assert_no_lua_errors(&env);
}

#[test]
fn a_forced_gossip_shows_its_sole_option() {
    let env = classic_env();
    supply_dialog(&env, vec![option(82, 9, "Archive")], Vec::new());
    env.exec("A_Admin.SetGossipDialogPresentation(true)")
        .unwrap();
    env.fire_event("GOSSIP_SHOW").unwrap();
    env.exec("assert(GossipFrame:IsShown()); gossipButton('Archive')")
        .unwrap();
    assert!(selected_options(&env).is_empty());
    assert_no_lua_errors(&env);
}

#[test]
fn an_option_with_a_price_asks_for_confirmation() {
    let env = classic_env();
    let options = vec![option(82, 9, "Archive"), option(17, 6, "Docks")];
    supply_dialog(&env, options, Vec::new());
    env.state()
        .borrow_mut()
        .gossip
        .option_actions
        .confirmations
        .insert(
            17,
            GossipOptionConfirmation {
                text: "Pay the ferry?".into(),
                cost: 170,
            },
        );
    env.fire_event("GOSSIP_SHOW").unwrap();
    env.exec("gossipButton('Docks'):Click()").unwrap();
    assert!(selected_options(&env).is_empty());
    env.exec(
        r#"
        local _, dialog = StaticPopup_Visible('GOSSIP_CONFIRM')
        assert(dialog, 'the confirmation dialog opens')
        assert(dialog.data == 17 and dialog.MoneyFrame:IsShown())
        StaticPopup_OnClick(dialog, 1)
        assert(not StaticPopup_Visible('GOSSIP_CONFIRM'))
        "#,
    )
    .unwrap();
    assert_eq!(selected_options(&env), [(17, Some(true))]);
    assert_no_lua_errors(&env);
}

#[test]
fn a_gossip_quest_opens_its_offer() {
    let env = classic_env();
    supply_dialog(&env, Vec::new(), vec![quest(60, "Kobold Candles")]);
    env.fire_event("GOSSIP_SHOW").unwrap();
    env.exec(
        r#"
        gossipButton('Kobold Candles'):Click()
        assert(QuestFrameDetailPanel:IsVisible() and GetQuestID() == 60)
        assert(QuestFrame_GetMaterial() == 'Parchment')
        "#,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .quest_log_entries
        .background_materials
        .insert(60, "Stone".into());
    env.exec("assert(QuestFrame_GetMaterial() == 'Stone')")
        .unwrap();
    assert_no_lua_errors(&env);
}

/// The stock window enables the Accept button when the text is complete.
#[test]
fn the_accept_button_of_an_offer_adds_the_quest() {
    let env = classic_env();
    env.exec("SetCVar('instantQuestText', '1')").unwrap();
    supply_dialog(&env, Vec::new(), vec![quest(60, "Kobold Candles")]);
    env.fire_event("GOSSIP_SHOW").unwrap();
    env.exec(
        r#"
        gossipButton('Kobold Candles'):Click()
        assert(QuestFrameDetailPanel:IsVisible())
        assert(not QuestFrameAcceptButton:IsEnabled(), 'the text is not complete')
        "#,
    )
    .unwrap();
    env.fire_on_update(0.1).unwrap();
    env.exec(
        r#"
        local listener, accepted = CreateFrame('Frame')
        listener:RegisterEvent('QUEST_ACCEPTED')
        listener:SetScript('OnEvent', function(_, _, ...) accepted = { ... } end)
        assert(QuestFrameAcceptButton:IsEnabled(), 'the text is complete')
        QuestFrameAcceptButton:Click()
        assert(accepted[2] == 60 and select(8, GetQuestLogTitle(accepted[1])) == 60)
        assert(not QuestFrame:IsShown(), 'the window closes')
        "#,
    )
    .unwrap();
    assert!(env.state().borrow().quest_log.contains(&60));
    assert_no_lua_errors(&env);
}

#[test]
fn the_decline_button_of_an_offer_adds_nothing() {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.OpenQuestNpc(60, 'Kobold Candles')
        C_GossipInfo.SelectAvailableQuest(60)
        assert(QuestFrameDetailPanel:IsVisible())
        QuestFrameDeclineButton:Click()
        assert(not QuestFrame:IsShown(), 'the window closes')
        "#,
    )
    .unwrap();
    assert!(!env.state().borrow().quest_log.contains(&60));
    assert_no_lua_errors(&env);
}

/// Opens the offer of quest 60, closes the window with `close`, and requires one
/// `QUEST_FINISHED`, no accepted quest and no pending offer.
fn assert_closes_the_offer(close: impl Fn(&WowLuaEnv)) {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.OpenQuestNpc(60, 'Kobold Candles')
        C_GossipInfo.SelectAvailableQuest(60)
        assert(QuestFrameDetailPanel:IsVisible())
        finished = 0
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('QUEST_FINISHED')
        listener:SetScript('OnEvent', function() finished = finished + 1 end)
        "#,
    )
    .unwrap();
    close(&env);
    env.exec("assert(not QuestFrame:IsShown() and finished == 1, finished)")
        .unwrap();
    let sim = env.state().borrow();
    assert!(sim.pending_quest_offer.is_none());
    assert!(!sim.quest_log.contains(&60));
    drop(sim);
    assert_no_lua_errors(&env);
}

#[test]
fn the_close_button_drops_the_offer() {
    assert_closes_the_offer(|env| env.exec("QuestFrameCloseButton:Click()").unwrap());
}

#[test]
fn the_escape_key_drops_the_offer() {
    assert_closes_the_offer(|env| env.send_key_press("ESCAPE", None).unwrap());
}

/// The greeting draws a complete active quest (`Classic/QuestFrame.lua:342`).
#[test]
fn the_greeting_of_a_quest_giver_opens_the_offer() {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.OpenMultiQuestNpc()
        assert(QuestFrameGreetingPanel:IsVisible())
        assert(IsActiveQuestLegendary(1) == false)
        QuestTitleButton3:Click()
        assert(QuestFrameDetailPanel:IsVisible())
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

/// `Classic/QuestFrame.lua:763`: zero hides the portrait, every other value shows it.
#[test]
fn an_offer_shows_only_a_supplied_portrait() {
    let env = classic_env();
    env.exec(
        r#"
        local portrait = QuestModelScene or QuestNPCModel
        A_Admin.OpenQuestNpc(60, 'Kobold Candles')
        C_GossipInfo.SelectAvailableQuest(60)
        assert(QuestFrameDetailPanel:IsVisible() and GetQuestPortraitGiver() == 0)
        assert(not portrait:IsShown(), 'no portrait')
        HideUIPanel(QuestFrame)

        A_Admin.SetQuestPortraitGiver(60, 50523, 'First greeting', 'First giver', 0)
        A_Admin.OpenQuestNpc(60, 'Kobold Candles')
        C_GossipInfo.SelectAvailableQuest(60)
        assert(portrait:IsVisible(), 'the supplied portrait')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn a_quest_giver_without_gossip_opens_the_quest_window() {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.OpenMultiQuestNpc()
        assert(QuestFrameGreetingPanel:IsVisible() and not GossipFrame:IsShown())
        assert(GetNumActiveQuests() == 2 and GetNumAvailableQuests() == 1)
        QuestTitleButton3:Click()
        assert(QuestFrameDetailPanel:IsVisible() and not QuestFrameGreetingPanel:IsShown())
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn an_option_row_has_the_declared_fields() {
    let env = WowLuaEnv::new().unwrap();
    let locked = GossipOption {
        status: 2,
        override_icon_id: Some(132060),
        failure_description: Some("Come back later.".into()),
        ..option(17, 6, "Docks")
    };
    supply_dialog(&env, vec![locked, option(82, 9, "Archive")], Vec::new());
    env.exec(
        r#"
        local locked, open = unpack(C_GossipInfo.GetOptions())
        assert(locked.status == Enum.GossipOptionStatus.Locked and locked.overrideIconID == 132060)
        assert(locked.failureDescription == 'Come back later.')
        assert(open.status == Enum.GossipOptionStatus.Available)
        assert(open.overrideIconID == nil and open.failureDescription == nil)
        assert(open.rewards == nil, 'GossipInfoDocumentation.lua:295 has no rewards')
        "#,
    )
    .unwrap();
}

#[test]
fn only_declared_gossip_functions_are_published() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for _, name in ipairs({'ForceGossip', 'GetNumActiveQuests', 'GetNumAvailableQuests',
            'GetCustomGossipDescriptionString', 'GetCompletedOptionDescriptionString',
            'SelectOption', 'SelectOptionByIndex'}) do
            assert(type(rawget(C_GossipInfo, name)) == 'function', name)
        end
        assert(rawget(C_GossipInfo, 'RefreshOptions') == nil)
        "#,
    )
    .unwrap();
}
