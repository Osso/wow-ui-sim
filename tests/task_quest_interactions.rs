#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::{
    WowLuaEnv,
    state::{QuestLogEntry, QuestRewardCurrency, QuestScenario},
};

const FIRST: i32 = 90001;
const SECOND: i32 = 90002;

fn supply_rows(env: &WowLuaEnv) {
    let entries = env.state().borrow().quest_log_entries.entries.clone();
    let map_tasks = vec![task(FIRST, 2248), task(SECOND, 2214)];
    env.supply_quest_scenario(QuestScenario {
        entries,
        map_tasks,
        ..Default::default()
    })
    .unwrap();
}

fn task(id: i32, map_id: i32) -> QuestLogEntry {
    let mut task = QuestLogEntry::new_supplied(id, format!("Task {id}"), false);
    task.is_world_quest = true;
    task.waypoint = Some((0.4, 0.6));
    task.map_id = Some(map_id);
    task
}

fn supply_currencies(env: &WowLuaEnv) -> i32 {
    let mut sim = env.state().borrow_mut();
    let row = &mut sim.quest_log_entries.entries[0];
    let quest = row.quest_id;
    row.currency_rewards = vec![
        currency(1166, "Timewarped Badge", 14, 10),
        currency(1792, "Honor", 29, 23),
    ];
    sim.quest_log_entries
        .currency_reward_choices
        .insert((quest, 2), currency(1792, "Chosen Honor", 9, 9));
    for (id, icon) in [(1166, 134400), (1792, 134414)] {
        let info = sim.currency_info.entry(id).or_default();
        info.currency_id = id;
        info.icon_file_id = icon;
        info.quality = 1;
    }
    quest
}

fn currency(id: i32, name: &str, total: i32, base: i32) -> QuestRewardCurrency {
    QuestRewardCurrency {
        currency_id: id,
        name: name.into(),
        texture: "Interface\\Icons\\INV_Misc_Coin_01".into(),
        total_reward_amount: total,
        base_reward_amount: Some(base),
    }
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_world_quest_tracking_distinguishes_two_watches(env: &WowLuaEnv) {
    supply_rows(env);
    env.exec(r#"
        local kind = Enum.QuestWatchType.Manual
        QuestUtil.TrackWorldQuest(90001, kind)
        QuestUtil.TrackWorldQuest(90002, kind)
        assert(WorldMap_IsWorldQuestEffectivelyTracked(90001))
        assert(WorldMap_IsWorldQuestEffectivelyTracked(90002))
        QuestUtil.UntrackWorldQuest(90001)
        assert(not WorldMap_IsWorldQuestEffectivelyTracked(90001))
        assert(WorldMap_IsWorldQuestEffectivelyTracked(90002))
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_tutorial_checks_quest_distance(env: &WowLuaEnv) {
    let quest = env.state().borrow().quest_log_entries.entries[0].quest_id;
    env.exec(&format!("TUTORIAL_QUEST_TO_WATCH = {quest}; A_Admin.SetTutorialFlag(10, true)")).unwrap();
    let before = env.state().borrow().tutorial_requests.iter().filter(|&&id| id == 4).count();
    for (squared, expected) in [(1_000_000, before), (25, before + 1)] {
        env.state().borrow_mut().quest_log_entries.quest_distances.insert(quest, (squared, true));
        env.exec("local frame = EventRegistry.frameEventFrame; frame:GetScript('OnUpdate')(frame, 3)").unwrap();
        let sim = env.state().borrow();
        assert_eq!(sim.tutorial_requests.iter().filter(|&&id| id == 4).count(), expected);
    }
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_objective_tracker_opens_each_task_map(env: &WowLuaEnv) {
    supply_rows(env);
    env.exec(r#"
        BonusObjectiveTracker.showWorldQuests = true
        for _, test in ipairs({{90001, 2248}, {90002, 2214}}) do
            BonusObjectiveTracker:OnBlockHeaderClick({id = test[1]}, 'LeftButton')
            assert(WorldMapFrame:GetMapID() == test[2])
        end
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_world_map_preloads_each_task_reward(env: &WowLuaEnv) {
    supply_rows(env);
    env.state().borrow_mut().quest_log_entries.pending_task_rewards.extend([FIRST, SECOND]);
    env.exec(r#"
        local notified = false
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('QUEST_DATA_LOAD_RESULT')
        listener:SetScript('OnEvent', function() notified = true end)
        for _, id in ipairs({90001, 90002}) do
            assert(not HaveQuestRewardData(id))
            assert(not WorldMap_GetWorldQuestRewardType(id))
            assert(HaveQuestRewardData(id))
        end
        assert(not WorldMap_GetWorldQuestRewardType(989898))
        assert(not HaveQuestRewardData(989898) and not notified)
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_world_map_reads_supplied_threat_quest_ids(env: &WowLuaEnv) {
    let quest = env.state().borrow().quest_log_entries.entries[0].quest_id;
    env.state().borrow_mut().quest_log_entries.threat_entry_flags.insert(quest, 8);
    for (first, second) in [(78001, 78002), (78006, 78003)] {
        let ids: (i32, i32) = env.eval(&THREAT_CONSUMER.replace("FIRST", &first.to_string()).replace("SECOND", &second.to_string())).unwrap();
        assert_eq!(ids, (first, second));
    }
}
}

#[cfg(feature = "client-retail")]
const THREAT_CONSUMER: &str = r#"
    local loc = Enum.MapOverlayDisplayLocation.TopLeft
    A_Admin.SetQuestMapSnapshot(string.format([[{"threatMaps":[2248],"threatQuests":[FIRST,SECOND],"bountyDisplays":{"2248":{"location":%d,"lockQuestId":0,"setId":98701,"isActivitySet":false}}}]], loc))
    WorldMapFrame:SetMapID(2248)
    local frame = CreateFrame('Frame', nil, WorldMapFrame, 'WorldMapThreatFrameTemplate')
    frame:Refresh()
    assert(frame.Background:IsShown() and not frame.ModelSceneTop:IsShown())
    return frame.threatQuests[1], frame.threatQuests[2]
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_housing_threshold_uses_quest_reward_currency(env: &WowLuaEnv) {
    let quest = supply_currencies(env);
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_HousingDashboard'))").unwrap();
    for expected in [1166, 1792] {
        let id: i32 = env.eval(&format!(r#"
            local threshold = CreateFrame('Frame', nil, UIParent, 'ProgressThresholdTemplate')
            threshold:Setup({{rewards={{{{title='Reward', description='Test', rewardQuestID={quest}}}}}}}, 0, false)
            return threshold.Reward.currencyID
        "#)).unwrap();
        assert_eq!(id, expected);
        env.state().borrow_mut().quest_log_entries.entries[0].currency_rewards.rotate_left(1);
    }
}
}

#[test]
fn task_quest_contract_reads_distinct_records_and_updates_world_watch_membership() {
    let env = WowLuaEnv::new().unwrap();
    supply_rows(&env);
    let quest = supply_currencies(&env);
    env.state()
        .borrow_mut()
        .quest_log_entries
        .quest_distances
        .extend([(FIRST, (25, true)), (SECOND, (6400, false))]);
    env.exec(&QUEST_CONTRACT.replace("QUEST_ID", &quest.to_string()))
        .unwrap();
}

const QUEST_CONTRACT: &str = r#"
    local log, task = C_QuestLog, C_TaskQuest
    assert(task.GetQuestZoneID(90001) == 2248 and task.GetQuestZoneID(90002) == 2214)
    local near, nearby = log.GetDistanceSqToQuest(90001)
    local far, farAway = log.GetDistanceSqToQuest(90002)
    assert(near == 25 and nearby and far == 6400 and not farAway)
    assert(select('#', log.GetDistanceSqToQuest(99999)) == 0)
    local currency = log.GetQuestRewardCurrencyInfo(QUEST_ID, 1, false)
    assert(currency.currencyID == 1166 and currency.bonusRewardAmount == 4 and currency.texture > 0)
    assert(log.GetQuestRewardCurrencyInfo(QUEST_ID, 2, false).currencyID == 1792)
    assert(log.GetQuestRewardCurrencyInfo(QUEST_ID, 1, true) == nil)
    local choice = log.GetQuestRewardCurrencyInfo(QUEST_ID, 2, true)
    assert(choice.currencyID == 1792 and choice.name == 'Chosen Honor')
    assert(log.AddWorldQuestWatch(90001, Enum.QuestWatchType.Automatic))
    assert(not log.AddWorldQuestWatch(90002, Enum.QuestWatchType.Automatic))
    assert(log.AddWorldQuestWatch(90002))
    assert(log.AddWorldQuestWatch(90001, Enum.QuestWatchType.Manual))
    assert(not log.AddWorldQuestWatch(90001, Enum.QuestWatchType.Manual))
    assert(log.GetNumWorldQuestWatches() == 2 and log.GetQuestIDForWorldQuestWatchIndex(2) == 90002)
    assert(log.RemoveWorldQuestWatch(90001) and not log.RemoveWorldQuestWatch(90001))
    assert(log.GetNumWorldQuestWatches() == 1 and log.GetQuestIDForWorldQuestWatchIndex(1) == 90002)
"#;
