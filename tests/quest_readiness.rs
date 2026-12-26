//! QL-2 authored readiness/dialog policy; no reward or native-parity claim.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn seed(env: &WowLuaEnv) {
    {
        let mut sim = env.state().borrow_mut();
        let mut entry = sim.quest_log_entries.entries[0].clone();
        entry.quest_id = 990002;
        entry.title = "Readiness fixture".into();
        entry.is_complete = false;
        entry.is_failed = false;
        entry.is_flagged_completed = false;
        sim.quest_log_entries.entries.push(entry);
        sim.quest_log.push(990002);
        sim.gossip.active = true;
        let mut row = sim
            .gossip
            .active_quests
            .first()
            .cloned()
            .unwrap_or_default();
        row.quest_id = 990002;
        row.title = "Readiness fixture".into();
        row.is_complete = Some(false);
        sim.gossip.active_quests = vec![row];
    }
    env.exec(include_str!("quest_readiness.lua")).unwrap();
}

fn consumer_env() -> WowLuaEnv {
    let cache = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path()
        .expect("current-profile cache required, no source replacement");
    let (env, loaded) = crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env(
        &cache,
        &[
            "Blizzard_AccessibilityTemplates",
            "Blizzard_UIPanels_Game",
            "Blizzard_ObjectiveTracker",
            "Blizzard_FrameXML",
            "Blizzard_SplashFrame",
            "Blizzard_WorldMap",
        ],
        &[],
    );
    assert!(loaded.iter().any(|name| name == "Blizzard_UIPanels_Game"));
    assert!(
        loaded
            .iter()
            .any(|name| name == "Blizzard_ObjectiveTracker")
    );
    seed(&env);
    env
}

#[test]
fn ql2_last_objective_commits_readiness_not_history_before_log_callback() {
    let env = WowLuaEnv::new().unwrap();
    seed(&env);
    env.exec("QL2.objectives(false); QL2.observe(); QL2.objectives(true)")
        .unwrap();
    let ready: bool = env
        .eval("return C_QuestLog.ReadyForTurnIn(990002)")
        .unwrap();
    assert!(
        ready,
        "QL-2 behavioral RED: finishing final objective must publish readiness"
    );
    env.exec("QL2.assertReady(); assert(QL2.committed == true); assert(QL2.autoCount == 0)")
        .unwrap();
    let other = WowLuaEnv::new().unwrap();
    seed(&other);
    other
        .exec("assert(not C_QuestLog.ReadyForTurnIn(990002))")
        .unwrap();
    env.exec("QL2.objectives(false); assert(not C_QuestLog.ReadyForTurnIn(990002))")
        .unwrap();
}

#[test]
fn ql2_explicit_readiness_rejects_unknown_failed_and_keeps_history_independent() {
    let env = WowLuaEnv::new().unwrap();
    seed(&env);
    env.exec("QL2.configure(true, false)").unwrap();
    let ready: bool = env
        .eval("return C_QuestLog.ReadyForTurnIn(990002)")
        .unwrap();
    assert!(ready, "explicit non-objective readiness must be supplied");
    env.exec("QL2.assertReady(); assert(not C_QuestLog.ReadyForTurnIn(123456))")
        .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let entry = sim
            .quest_log_entries
            .entries
            .iter_mut()
            .find(|e| e.quest_id == 990002)
            .unwrap();
        entry.is_failed = true;
    }
    env.exec("assert(not C_QuestLog.ReadyForTurnIn(990002)); QL2.configure(true, false); assert(not C_QuestLog.ReadyForTurnIn(990002))")
        .unwrap();
    // Historical flag alone must not make an active incomplete quest ready/complete.
    {
        let mut sim = env.state().borrow_mut();
        let entry = sim
            .quest_log_entries
            .entries
            .iter_mut()
            .find(|e| e.quest_id == 990002)
            .unwrap();
        entry.is_failed = false;
        entry.is_complete = false;
        entry.is_flagged_completed = true;
        sim.quest_log_entries.completed_quest_ids.insert(990002);
    }
    env.exec("QL2.configure(false, false); assert(not C_QuestLog.ReadyForTurnIn(990002)); assert(not C_QuestLog.IsComplete(990002)); assert(C_QuestLog.IsQuestFlaggedCompleted(990002))")
        .unwrap();
}

#[test]
fn ql2_original_gossip_refresh_and_click_use_live_readiness() {
    let env = consumer_env();
    let errors_before = env.state().borrow().lua_error_counts.clone();
    env.exec("QL2.objectives(false); GossipFrame.gossipOptions = {}; GossipFrame:Update(); GossipFrame:RegisterEvent('QUEST_LOG_UPDATE'); QL2.objectives(true)")
        .unwrap();
    let row_ready: bool = env.eval("return QL2.gossipReady()").unwrap();
    assert!(
        row_ready,
        "original GossipFrame data provider must refresh active row readiness"
    );
    env.exec("QL2.clickGossip(); assert(QuestFrameRewardPanel:IsShown()); QL2.assertReady()")
        .unwrap();
    env.exec("QL2.objectives(false); QL2.clickGossip(); assert(QuestFrameProgressPanel:IsShown()); assert(not QuestFrameCompleteButton:IsEnabled())")
        .unwrap();
    // Both public selectors must resolve current rich state, not cached row flags.
    env.exec("QL2.objectives(true); SelectActiveQuest(1); assert(QuestFrameRewardPanel:IsShown()); QL2.assertReady()")
        .unwrap();
    assert_eq!(
        env.state().borrow().lua_error_counts,
        errors_before,
        "no swallowed consumer errors"
    );
}

#[test]
fn ql2_original_progress_button_advances_once_without_grant_or_turn_in() {
    let env = consumer_env();
    let errors_before = env.state().borrow().lua_error_counts.clone();
    env.exec("QL2.objectives(false); QL2.clickGossip(); QL2.observe(); if type(CompleteQuest) == 'function' then QuestProgressCompleteButton_OnClick() end")
        .unwrap();
    env.exec("assert(QL2.completeCount == 0); assert(QuestFrameProgressPanel:IsShown()); QL2.objectives(true)")
        .unwrap();
    let ready: bool = env
        .eval("return type(IsQuestCompletable) == 'function' and IsQuestCompletable()")
        .unwrap();
    assert!(
        ready,
        "selected live progress interaction must become completable"
    );
    let before = {
        let sim = env.state().borrow();
        (
            sim.quest_log.clone(),
            sim.quest_log_entries.completed_quest_ids.clone(),
            sim.player.money,
            sim.player.xp,
        )
    };
    env.exec("assert(QuestFrameCompleteButton:IsEnabled()); QuestProgressCompleteButton_OnClick(); QuestProgressCompleteButton_OnClick(); assert(QL2.completeCount == 1); assert(QuestFrameRewardPanel:IsShown()); QL2.assertReady(); assert(QL2.turnInCount == 0)")
        .unwrap();
    let sim = env.state().borrow();
    assert_eq!(
        (
            sim.quest_log.clone(),
            sim.quest_log_entries.completed_quest_ids.clone(),
            sim.player.money,
            sim.player.xp
        ),
        before
    );
    drop(sim);
    env.exec("A_Admin.CloseQuestNpc(); QuestProgressCompleteButton_OnClick(); assert(QL2.completeCount == 1)")
        .unwrap();
    assert_eq!(
        env.state().borrow().lua_error_counts,
        errors_before,
        "no swallowed consumer errors"
    );
}

#[test]
fn ql2_opt_in_autocomplete_reaches_original_tracker_popup_once_not_turn_in() {
    let env = consumer_env();
    let errors_before = env.state().borrow().lua_error_counts.clone();
    env.exec("QuestObjectiveTracker:RegisterEvent('QUEST_AUTOCOMPLETE'); QL2.configure(false, true); QL2.objectives(false); QL2.observe(); QL2.objectives(true); QL2.objectives(true)")
        .unwrap();
    let count: i32 = env.eval("return QL2.autoCount").unwrap();
    assert_eq!(
        count, 1,
        "opt-in final progress publishes one QUEST_AUTOCOMPLETE"
    );
    env.exec("assert(QL2.autoPayload == '1:990002'); QL2.assertReady(); assert(QL2.turnInCount == 0); QL2.assertPopup(); QL2.objectives(false); QL2.objectives(true); assert(QL2.autoCount == 1)")
        .unwrap();
    assert_eq!(
        env.state().borrow().lua_error_counts,
        errors_before,
        "no swallowed consumer errors"
    );
}

const GOSSIP_DIALOG_CASE: &str = r#"
    A_Admin.OpenQuestNpc(990002, "A trial")
    assert(C_GossipInfo.GetNumAvailableQuests() == 1, "first available count")
    assert(C_GossipInfo.GetNumActiveQuests() == 0, "first active count")
    A_Admin.SetGossipDialogPresentation(true, "Choose a trial", "Trial done")
    assert(C_GossipInfo.ForceGossip())
    assert(C_GossipInfo.GetCustomGossipDescriptionString() == "Choose a trial")
    assert(C_GossipInfo.GetCompletedOptionDescriptionString() == "Trial done")
    A_Admin.CloseQuestNpc()
    A_Admin.OpenMultiQuestNpc()
    assert(C_GossipInfo.GetNumAvailableQuests() == 1, "second available count")
    assert(C_GossipInfo.GetNumActiveQuests() == 2, "second active count")
    assert(not C_GossipInfo.ForceGossip())
    assert(C_GossipInfo.GetCustomGossipDescriptionString() == nil)
    assert(C_GossipInfo.GetCompletedOptionDescriptionString() == nil)
    A_Admin.SetGossipDialogPresentation(false, "Choose a reward", "Claimed")
    assert(C_GossipInfo.GetCustomGossipDescriptionString() == "Choose a reward")
    assert(C_GossipInfo.GetCompletedOptionDescriptionString() == "Claimed")
    C_GossipInfo.CloseGossip()
    assert(C_GossipInfo.GetNumAvailableQuests() == 0)
    assert(C_GossipInfo.GetNumActiveQuests() == 0)
    assert(C_GossipInfo.GetCustomGossipDescriptionString() == nil)
"#;

#[test]
fn gossip_dialog_reads_current_npc_state() {
    let env = consumer_env();
    env.exec(GOSSIP_DIALOG_CASE).unwrap();
}

#[test]
fn original_gossip_rows_preserve_optional_fields_and_order() {
    use wow_ui_sim::lua_api::state::GossipQuestRow;
    let env = consumer_env();
    let make_row = |id, repeatable, is_complete| GossipQuestRow {
        quest_id: id,
        title: format!("Quest {id}"),
        quest_level: 23,
        quest_info_id: 0,
        repeatable,
        is_complete,
        frequency: Some(0),
        ..Default::default()
    };
    {
        let mut sim = env.state().borrow_mut();
        sim.gossip.available_quests = vec![make_row(990030, Some(true), None)];
        sim.gossip.active_quests = vec![
            make_row(990031, Some(false), Some(false)),
            make_row(990032, None, None),
        ];
    }
    env.exec(GOSSIP_ROWS).unwrap();
}

const GOSSIP_ROWS: &str = r#"
    GossipFrame.gossipOptions = {}
    GossipFrame:Update()
    local rows = {}
    for _, element in GossipFrame.GreetingPanel.ScrollBox:GetDataProvider():Enumerate() do
        if element.info and element.info.questID then
            assert(element.index == #rows + 1)
            rows[#rows + 1] = element.info
        end
    end
    assert(#rows == 3)
    assert(rows[1].questID == 990030 and rows[1].repeatable == true)
    assert(rows[2].questID == 990031 and rows[2].repeatable == false)
    assert(rows[3].questID == 990032 and rows[3].repeatable == nil)
    assert(rows[1].isComplete == nil and rows[2].isComplete == false)
    assert(rows[3].isComplete == nil, 'absent active completion remains nil')
    for _, row in ipairs(rows) do
        assert(row.frequency == 0 and row.questLevel == 23 and row.questInfoID == 0)
        assert(row.title == 'Quest '..row.questID)
        assert(row.isTrivial == false and row.isIgnored == false and row.isImportant == false)
        assert(row.isLegendary == false and row.isMeta == false)
    end
"#;
