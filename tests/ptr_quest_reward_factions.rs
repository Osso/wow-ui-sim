#![cfg(feature = "client-ptr")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn supply_factions(env: &WowLuaEnv) {
    env.exec("A_Admin.SetQuestLogEntry(80101, 'Supplies', false)")
        .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.selected_quest_log_id = Some(80101);
        let log = &mut sim.quest_log_entries;
        let quest = log
            .entries
            .iter_mut()
            .find(|q| q.quest_id == 80101)
            .unwrap();
        quest.reward_factions = vec![(47, 250)];
        log.offer
            .major_faction_rewards
            .insert(80101, vec![(2507, 120)]);
    }
}

#[test]
fn ptr_selected_factions_and_explicit_major_rewards_stay_distinct() {
    let env = WowLuaEnv::new().unwrap();
    supply_factions(&env);
    env.exec("ProcessQuestLogRewardFactions()").unwrap();
    assert_eq!(
        env.state()
            .borrow()
            .quest_log_entries
            .processed_reward_factions,
        [(47, 250)]
    );
    env.state().borrow_mut().selected_quest_log_id = None;
    env.exec(
        r#"
        ProcessQuestLogRewardFactions()
        local get = C_QuestLog.GetQuestLogMajorFactionReputationRewards
        local row = get(80101)[1]
        assert(row.factionID == 2507 and row.rewardAmount == 120)
        assert(select('#', get(999999)) == 0)
    "#,
    )
    .unwrap();
    assert!(
        env.state()
            .borrow()
            .quest_log_entries
            .processed_reward_factions
            .is_empty()
    );
}
