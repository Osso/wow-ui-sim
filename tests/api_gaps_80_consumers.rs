#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const QUEST_CHOICE_REQUIRED: &str = r#"
    local observed = {}
    local observer = CreateFrame('Frame')
    observer:RegisterEvent('UI_ERROR_MESSAGE')
    observer:SetScript('OnEvent', function(_, _, code, text)
        observed[#observed + 1] = {code, text}
    end)
    for _, count in ipairs({2, 3}) do
        local questID = 80010 + count
        A_Admin.SetQuestLogEntry(questID, 'Reward choice', true)
        local choices = {}
        for i = 1, count do
            choices[i] = {name = 'Reward ' .. i, texture = 'Interface\\Icons\\INV_Sword_04', count = 1, quality = 3, isUsable = true}
        end
        A_Admin.SetQuestRewardChoices(questID, choices)
        A_Admin.OpenMultiQuestNpc()
        C_GossipInfo.SelectActiveQuest(questID)
        assert(GetNumQuestChoices() == count)
        QuestInfoFrame.itemChoice = 0
        local before = #observed
        QuestRewardCompleteButton_OnClick()
        assert(#observed == before + 1, 'missing choice must produce an error')
        assert(observed[#observed][1] == LE_GAME_ERR_QUEST_MUST_CHOOSE)
        assert(observed[#observed][2] == ERR_QUEST_MUST_CHOOSE)
        assert(C_QuestLog.GetLogIndexForQuestID(questID))
        QuestInfoFrame.itemChoice = count
        QuestRewardCompleteButton_OnClick()
        assert(#observed == before + 1, 'valid choice must not produce an error')
        assert(C_QuestLog.GetLogIndexForQuestID(questID) == nil)
    end
"#;

prefork_full_ui_case! {
fn quest_completion_requires_a_reward_choice(env: &WowLuaEnv) {
    env.exec(QUEST_CHOICE_REQUIRED).unwrap();
}
}
