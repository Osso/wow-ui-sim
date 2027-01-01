//! Presentation and reward values of a quest, with the stock quest windows as consumers.
//! Contract: `docs/specs/quest-details.md`.

use crate::common::panel_fixtures::started_panel_env;

/// Honor and profession points belong to the quest ID on every client.
#[test]
fn honor_and_skill_points_follow_the_selected_quest() {
    let env = started_panel_env();
    env.state().borrow_mut().selected_quest_log_id = Some(80000);
    env.exec(
        r#"
        assert(GetQuestLogRewardHonor() == 0 and GetRewardHonor() == 0)
        A_Admin.SetQuestRewardHonor(80000, 250)
        assert(GetQuestLogRewardHonor() == 250 and GetRewardHonor() == 250)
        assert(not pcall(A_Admin.SetQuestRewardHonor, 0, 1))
        if GetQuestLogRewardSkillPoints then
            assert(GetQuestLogRewardSkillPoints() == nil)
            A_Admin.SetQuestRewardSkillPoints(80000, "Mining", 134708, 5)
            local name, icon, points = GetQuestLogRewardSkillPoints()
            assert(name == "Mining" and icon == 134708 and points == 5)
            A_Admin.SetQuestRewardSkillPoints(80000, nil)
            assert(GetRewardSkillPoints() == nil)
        end
    "#,
    )
    .unwrap();
}

#[cfg(modern_retail_api)]
mod modern {
    use super::started_panel_env;
    use wow_ui_sim::lua_api::WowLuaEnv;

    /// The text of one line in the tracker block of quest 80000.
    fn tracker_line(env: &WowLuaEnv, key: &str) -> Option<String> {
        env.exec("QuestObjectiveTracker:MarkDirty(); ObjectiveTrackerFrame:Update()")
            .unwrap();
        env.eval(&format!(
            r#"
            local block = QuestObjectiveTracker:GetExistingBlock(80000)
            local line = block and block.usedLines["{key}"]
            return line and line.Text:GetText()
            "#
        ))
        .unwrap()
    }

    fn watched_quest_env(complete: bool) -> WowLuaEnv {
        let env = started_panel_env();
        // A block that the tracker has already first shows how its objectives end.
        env.exec("C_QuestLog.RemoveQuestWatch(80000); QuestObjectiveTracker:MarkDirty(); ObjectiveTrackerFrame:Update()")
            .unwrap();
        env.exec(&format!(
            "A_Admin.SetQuestLogEntry(80000, 'Test quest', {complete}); C_QuestLog.AddQuestWatch(80000)"
        ))
        .unwrap();
        env
    }

    #[test]
    fn tracker_shows_the_completion_text_of_the_quest() {
        let env = watched_quest_env(true);
        assert_eq!(
            tracker_line(&env, "QuestComplete"),
            env.eval("return QUEST_WATCH_QUEST_READY").unwrap()
        );
        env.exec("A_Admin.SetQuestDetails(80000, { completionText = 'Return to Moira' })")
            .unwrap();
        assert_eq!(
            tracker_line(&env, "QuestComplete").as_deref(),
            Some("Return to Moira")
        );
    }

    #[test]
    fn tracker_shows_the_waypoint_in_place_of_ready_for_turn_in() {
        let env = watched_quest_env(true);
        env.exec("A_Admin.SetQuestDetails(80000, { waypointText = 'Take the portal' })")
            .unwrap();
        assert_eq!(
            tracker_line(&env, "Waypoint").as_deref(),
            Some("Take the portal")
        );
        assert_eq!(tracker_line(&env, "QuestComplete"), None);
    }

    /// `CanShowTimerBar` of the Forever tracker is false.
    #[cfg(not(feature = "client-wowforever"))]
    #[test]
    fn tracker_shows_a_bar_for_a_running_quest_timer() {
        let env = watched_quest_env(false);
        env.exec(
            r#"
            assert(C_QuestLog.GetTimeAllowed(80000) == nil)
            A_Admin.SetQuestTimer(80000, 90)
            local total, elapsed = C_QuestLog.GetTimeAllowed(80000)
            assert(total == 90 and elapsed >= 0 and elapsed < 90)
            QuestObjectiveTracker:MarkDirty()
            ObjectiveTrackerFrame:Update()
            local _, bar = next(QuestObjectiveTracker.usedTimerBars or {})
            local _, limit = bar.Bar:GetMinMaxValues()
            assert(limit == 90, "no timer bar")
        "#,
        )
        .unwrap();
    }

    #[test]
    fn quest_window_shows_honor_points_group_size_and_theme() {
        let env = watched_quest_env(false);
        env.state().borrow_mut().selected_quest_log_id = Some(80000);
        env.exec(
            r#"
            C_CVar.SetCVar("questTextContrast", "0")
            QuestInfoFrame.questLog = false
            assert(QuestInfo_ShowGroupSize() == nil)
            A_Admin.SetQuestDetails(80000, { suggestedGroupSize = 3, isSequenced = true })
            assert(QuestInfo_ShowGroupSize() == QuestInfoGroupSize)
            assert(QuestInfoGroupSize:GetText() == format(QUEST_SUGGESTED_GROUP_NUM, 3))
            assert(C_QuestLog.GetInfo(C_QuestLog.GetLogIndexForQuestID(80000)).suggestedGroup == 3)
            assert(IsQuestSequenced(80000) and not C_QuestLog.IsThreatQuest(80000))

            A_Admin.SetQuestRewardHonor(80000, 250)
            A_Admin.SetQuestRewardSkillPoints(80000, "Mining", 134708, 5)
            QuestFrameRewardPanel:Show()
            QuestFrame:Show()
            QuestInfo_Display(QUEST_TEMPLATE_REWARD, QuestRewardScrollChildFrame, QuestFrameCompleteQuestButton)
            local rewards = QuestInfoFrame.rewardsFrame
            assert(rewards.HonorFrame.Count:GetText() == "250")
            assert(rewards.SkillPointFrame:IsShown())
            assert(rewards.SkillPointFrame.Name:GetText() == format(BONUS_SKILLPOINTS, "Mining"))
        "#,
        )
        .unwrap();
    }

    /// `QuestUtil.GetThreatPOIIcon` reads the theme, else it gives its own icon.
    #[test]
    fn a_threat_quest_takes_its_icon_from_the_theme() {
        let env = started_panel_env();
        env.exec(
            r#"
            assert(C_QuestLog.GetQuestDetailsTheme(80000) == nil)
            assert(QuestUtil.GetThreatPOIIcon(80000) == "worldquest-icon-nzoth")
            A_Admin.SetQuestDetails(80000, { isThreat = true, theme = {
                background = "QuestBG-Parchment", seal = "", signature = "Moira", poiIcon = "worldquest-icon-pvp-ffa",
            } })
            assert(C_QuestLog.IsThreatQuest(80000))
            assert(QuestUtil.GetThreatPOIIcon(80000) == "worldquest-icon-pvp-ffa")
            assert(C_QuestLog.GetQuestDetailsTheme(80000).signature == "Moira")
            assert(not pcall(A_Admin.SetQuestDetails, 80000, { theme = {} }))
        "#,
        )
        .unwrap();
    }
}
