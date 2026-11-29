#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[cfg(feature = "client-retail")]
#[test]
fn campaign_header_does_not_infer_progress_from_quest_associations() {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let (env, loaded) = crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env(
        &ui,
        &["Blizzard_ObjectAPI", "Blizzard_UIPanels_Game"],
        &[],
    );
    assert!(loaded.iter().any(|name| name == "Blizzard_UIPanels_Game"));
    {
        let mut sim = env.state().borrow_mut();
        let log = &mut sim.quest_log_entries;
        log.entries.clear();
        log.completed_quest_ids.clear();
        log.campaign_ids.extend([(91001, 101), (91002, 102)]);
        log.campaign_chapter_ids.insert(101, vec![201, 202]);
        log.completed_quest_ids.insert(91001);
        let mut active = wow_ui_sim::lua_api::state::QuestLogState::seeded()
            .entries
            .remove(0);
        active.quest_id = 91002;
        active.is_complete = false;
        log.entries.push(active);
    }
    env.exec(r#"
        local chapters = C_CampaignInfo.GetChapterIDs(101)
        assert(#chapters == 2 and chapters[1] == 201 and chapters[2] == 202, "supplied chapters")
        assert(C_CampaignInfo.GetChapterIDs(102) == nil, "absent chapters")
        assert(C_CampaignInfo.GetCampaignInfo(999999) == nil, 'unknown campaign info')
        C_CampaignInfo.GetCampaignInfo = function(id) return { id = id } end
        local function check(id)
            local h = { UpdateTextureKit = function() end, UpdateComplete = function(self, v) self.result = v end,
                UpdateTitle = function() end, UpdateProgress = function() end,
                UpdateNextObjective = function() end, MarkDirty = function() end, Show = function() end }
            CampaignHeaderDisplayMixin.SetCampaign(h, id)
            assert(h.result == false, 'missing campaign data must not show completion for ' .. id)
        end
        check(101)
        check(102)
        assert(C_QuestLog.GetInfo(2).campaignID == 102, 'quest log campaign ID')
        assert(C_CampaignInfo.GetCampaignID(91001) == 101, 'quest campaign lookup')
        assert(C_CampaignInfo.GetState(999999) == Enum.CampaignState.Invalid, 'unknown state')
    "#).expect("selected Blizzard campaign header does not infer quest progress");
}

#[cfg(feature = "client-retail")]
#[test]
fn campaign_chapters_project_supplied_ids() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.state()
        .borrow_mut()
        .quest_log_entries
        .campaign_chapter_ids
        .insert(101, vec![201, 202]);
    env.exec(
        r#"
        local chapters = C_CampaignInfo.GetChapterIDs(101)
        assert(#chapters == 2 and chapters[1] == 201 and chapters[2] == 202)
        assert(C_CampaignInfo.GetChapterIDs(102) == nil)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
const CHAPTER_CONSUMER_PROJECTION: &str = r#"
    local a = CampaignChapterCache:Get(310)
    local b = CampaignChapterCache:Get(320)
    assert(a.name == "Landing" and a.description == "First task" and a.rewardQuestID == 910)
    assert(b.name == "Departure" and b.description == "Last task" and b.rewardQuestID == 920)
"#;

const CHAPTER_API_PROJECTION: &str = r#"
    assert(C_CampaignInfo.GetCurrentChapterID(101) == 310)
    assert(C_CampaignInfo.GetCurrentChapterID(102) == 320)
    assert(C_CampaignInfo.GetCurrentChapterID(103) == nil)
    local reason = C_CampaignInfo.GetFailureReason(101)
    assert(reason.text == "Complete prerequisite" and reason.questID == 900 and reason.mapID == nil)
    reason = C_CampaignInfo.GetFailureReason(102)
    assert(reason.text == "Visit the coast" and reason.questID == nil and reason.mapID == 42)
    assert(C_CampaignInfo.GetFailureReason(103) == nil)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn campaign_chapter_metadata_and_progress() {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let (env, _) = crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env(
        &ui, &["Blizzard_ObjectAPI"], &[],
    );
    populate_chapters(&env);
    env.exec(CHAPTER_CONSUMER_PROJECTION).unwrap();
    env.exec(CHAPTER_API_PROJECTION).unwrap();
}

fn populate_chapters(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    use wow_ui_sim::c_api::c_campaign_info::{CampaignChapterInfo, CampaignFailureReason};
    let mut sim = env.state().borrow_mut();
    let log = &mut sim.quest_log_entries;
    for (id, name, description, reward) in [(310, "Landing", "First task", 910), (320, "Departure", "Last task", 920)] {
        log.campaign_chapters.insert(id, CampaignChapterInfo { name: name.into(), description: description.into(), reward_quest_id: reward });
    }
    log.current_campaign_chapters.extend([(101, 310), (102, 320)]);
    for (id, text, quest_id, map_id) in [(101, "Complete prerequisite", Some(900), None), (102, "Visit the coast", None, Some(42))] {
        log.campaign_failures.insert(id, CampaignFailureReason { text: text.into(), quest_id, map_id });
    }
}

// Forever ObjectAPI.toc:11–12 limits CampaignChapter.lua to mainline.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_campaign_chapter_metadata_and_progress() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    populate_chapters(&env);
    env.exec(r#"
        local a = C_CampaignInfo.GetCampaignChapterInfo(310)
        local b = C_CampaignInfo.GetCampaignChapterInfo(320)
        assert(a.name == "Landing" and a.description == "First task" and a.rewardQuestID == 910)
        assert(b.name == "Departure" and b.description == "Last task" and b.rewardQuestID == 920)
    "#).unwrap();
    env.exec(CHAPTER_API_PROJECTION).unwrap();
}
