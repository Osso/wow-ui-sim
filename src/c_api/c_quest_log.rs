pub use sim_base::c_api::c_quest_log::QuestAdditionalHighlights;
pub use sim_base::c_api::c_quest_log::QuestInfoEntryFlags;
pub(crate) use sim_quests::c_api::c_quest_log::QuestLogIndexKind;
pub(crate) use sim_quests::c_api::c_quest_log::classify_quest_log_index;
#[cfg(modern_retail_api)]
pub(crate) use sim_quests::c_api::c_quest_log::legacy_quest_log_time_left;
pub(super) use sim_quests::c_api::c_quest_log::register;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_quests::c_api::c_quest_log::register_admin;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_quests::c_api::c_quest_log::register_calling_admin;
pub(crate) use sim_quests::c_api::c_quest_log::register_info_queries;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_quests::c_api::c_quest_log::register_zone_story_admin;
pub(crate) mod campaign_headers;
pub(crate) mod details;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod offer_classification;
pub mod portrait;
pub(crate) mod quest_timer;

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn quest_log_title_projects_current_log_indices() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetQuestLogEntry(990001, 'First journey', false)
        A_Admin.SetQuestLogEntry(990002, 'Second journey', true)
        local a = C_QuestLog.GetLogIndexForQuestID(990001)
        local b = C_QuestLog.GetLogIndexForQuestID(990002)
        assert(a ~= b)
        assert(C_QuestLog.GetTitleForLogIndex(a) == 'First journey')
        assert(C_QuestLog.GetTitleForLogIndex(b) == 'Second journey')
        assert(C_QuestLog.GetTitleForLogIndex(1) == C_QuestLog.GetInfo(1).title)
        assert(C_QuestLog.GetTitleForLogIndex(100000) == nil)
    "#,
        )
        .unwrap();
}

#[cfg(all(test, feature = "client-retail"))]
mod r88e2_tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn quest_task_no_row_uses_verified_lookup_priority() {
        let env = WowLuaEnv::new().unwrap();
        {
            let mut sim = env.state().borrow_mut();
            let quests = &mut sim.quest_log_entries;
            quests.task_category_five.extend([101_001, 101_002]);
            quests
                .task_list_lookup_matches
                .extend([101_001, 101_005, 101_006]);
            quests.task_record_values.extend([
                (101_002, 3),
                (101_003, 3),
                (101_004, 5),
                (101_005, 2),
            ]);
            let id = quests.entries[0].quest_id;
            quests.task_category_five.insert(id);
            quests.task_list_lookup_matches.insert(id);
            let mut duplicate = quests.entries[0].clone();
            duplicate.info_flags.is_task = true;
            quests.entries.push(duplicate);
        }
        env.exec(
            r#"
            assert(C_QuestLog.IsQuestTask(101001))
            assert(not C_QuestLog.IsQuestTask(101002))
            assert(C_QuestLog.IsQuestTask(101003))
            assert(C_QuestLog.IsQuestTask(101004))
            assert(not C_QuestLog.IsQuestTask(101005))
            assert(C_QuestLog.IsQuestTask(101006))
            assert(not C_QuestLog.IsQuestTask(101007))
            local row = C_QuestLog.GetInfo(2)
            assert(not row.isTask and not C_QuestLog.IsQuestTask(row.questID))
            local last = C_QuestLog.GetNumQuestLogEntries()
            assert(C_QuestLog.GetInfo(last).isTask)
        "#,
        )
        .unwrap();
    }
}
