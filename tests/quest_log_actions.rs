#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn original_quest_abandon_popup_marks_then_removes_selected_quest() {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::event_log::install(&env);
    env.exec(r#"
        local log = C_QuestLog
        A_Admin.SetQuestLogEntry(990001, 'Recover the relic', false)
        A_Admin.SetQuestLogEntry(990002, 'Walk to the camp', false)
        A_Admin.AddBagItem(0, 1, 6948, 1)
        A_Admin.AddBagItem(0, 2, 117, 1)
        A_Admin.SetQuestAbandonItems(990001, '[6948]')
        log.AddQuestWatch(990001)
        log.SetSelectedQuest(990002)
        QuestMapQuestOptions_AbandonQuest(990001)
        assert(log.GetSelectedQuest() == 990002)
        assert(log.GetAbandonQuest() == 990001)
        assert(log.GetAbandonQuestItems()[1] == 6948)
        assert(log.IsOnQuest(990001) and log.IsOnQuest(990002))
        local popup = assert(StaticPopup_FindVisible('ABANDON_QUEST_WITH_ITEMS'))
        EventLog = {}
        popup:GetButton1():Click()
        local sent = {}
        for _, line in ipairs(EventLog) do
            if line:find('^QUEST_REMOVED') or line == 'QUEST_LOG_UPDATE' then sent[#sent + 1] = line end
        end
        sent = table.concat(sent, ' ')
        assert(sent == 'QUEST_REMOVED|990001|false QUEST_LOG_UPDATE', sent)
        assert(not log.IsOnQuest(990001) and log.IsOnQuest(990002))
        assert(log.GetQuestWatchType(990001) == nil)
        assert(C_Container.GetContainerItemID(0, 1) == nil)
        assert(C_Container.GetContainerItemID(0, 2) == 117)
        QuestMapQuestOptions_AbandonQuest(990002)
        assert(log.GetAbandonQuest() == 990002)
        assert(log.GetAbandonQuestItems() == nil)
        assert(StaticPopup_FindVisible('ABANDON_QUEST')):GetButton1():Click()
        assert(not log.IsOnQuest(990002))
    "#).unwrap();
}

#[test]
fn quest_log_header_and_major_rewards_follow_quest_identity() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local log = C_QuestLog
        A_Admin.SetQuestLogEntry(990001, 'First journey', false)
        A_Admin.SetQuestLogEntry(990002, 'Second journey', false)
        A_Admin.SetQuestMajorFactionRewards(990001, '[[2507,300],[2508,120]]')
        A_Admin.SetQuestMajorFactionRewards(990002, '[[2507,50]]')
        local first = log.GetQuestLogMajorFactionReputationRewards(990001)
        local second = log.GetQuestLogMajorFactionReputationRewards(990002)
        assert(#first == 2 and first[1].factionID == 2507 and first[1].rewardAmount == 300)
        assert(#second == 1 and second[1].factionID == 2507 and second[1].rewardAmount == 50)
        assert(log.DoesQuestAwardReputationWithFaction(990001, 2508))
        assert(not log.DoesQuestAwardReputationWithFaction(990002, 2508))
        assert(log.GetInfo(log.GetHeaderIndexForQuest(990001)).isHeader)
        assert(log.GetInfo(log.GetHeaderIndexForQuest(990002)).isHeader)
        assert(log.GetHeaderIndexForQuest(999999) == nil)
        log.SetSelectedQuest(990001)
        log.SetAbandonQuest()
        log.AbandonQuest()
        assert(log.GetHeaderIndexForQuest(990001) == nil)
        assert(log.GetQuestLogMajorFactionReputationRewards(990001) == nil)
        assert(not log.DoesQuestAwardReputationWithFaction(990001, 2507))
        assert(log.GetQuestLogMajorFactionReputationRewards(990002)[1].rewardAmount == 50)
    "#,
    )
    .unwrap();
}
