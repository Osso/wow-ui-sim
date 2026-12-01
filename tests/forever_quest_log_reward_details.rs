#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::{
    WowLuaEnv,
    state::{QuestLogEntry, QuestRewardItem, QuestScenario},
};

#[test]
fn original_quest_rows_open_details_with_distinct_rewards() {
    let env = crate::common::forever_game_env();
    let awards = [(88001, 8, (47, 250)), (88002, 3, (72, 80))];
    let entries = awards.map(|(quest, count, faction)| quest_with_reward(quest, count, faction));
    env.supply_quest_scenario(QuestScenario {
        entries: entries.into(),
        ..Default::default()
    })
    .unwrap();
    env.exec("A_Admin.FireEvent('QUEST_LOG_UPDATE'); ToggleQuestLog()")
        .unwrap();
    for (quest, count, faction) in awards {
        check_quest_detail(&env, quest, count);
        let sim = env.state().borrow();
        assert_eq!(sim.quest_log_entries.processed_reward_factions, [faction]);
    }
}

fn quest_with_reward(quest: i32, count: i32, faction: (i32, i32)) -> QuestLogEntry {
    let mut entry = QuestLogEntry::new_supplied(quest, format!("Gather supplies {quest}"), false);
    entry.reward_factions.push(faction);
    entry.reward_items.push(QuestRewardItem {
        item_id: Some(2840),
        name: "Copper Bar".into(),
        texture: "Interface/Icons/INV_Ingot_02".into(),
        count,
        quality: 1,
        is_usable: true,
    });
    entry
}

fn check_quest_detail(env: &WowLuaEnv, quest: i32, count: i32) {
    env.exec(&format!(
        r#"
        local row = assert(QuestLogQuests_GetQuestButton({quest}))
        assert(row:IsVisible(), 'quest row not visible')
        row:GetScript('OnClick')(row, 'LeftButton')
        local detail = QuestMapFrame.DetailsFrame
        assert(detail:IsVisible() and detail.questID == {quest}, 'wrong quest details')
        local reward = detail.RewardsFrameContainer.RewardsFrame.RewardButtons[1]
        assert(reward:IsVisible(), 'reward button not visible')
        assert(reward.Name:GetText() == 'Copper Bar', 'reward name missing')
        assert(tonumber(reward.Count:GetText()) == {count}, 'wrong reward quantity')
        QuestMapFrame_ReturnFromQuestDetails()
        "#
    ))
    .unwrap();
}
