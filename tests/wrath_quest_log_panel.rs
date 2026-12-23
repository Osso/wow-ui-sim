//! Wrath quest log, watch list and quest-giver decline through the original FrameXML.
#![cfg(feature = "client-wrath")]

#[path = "common/wrath_full_ui.rs"]
mod wrath_full_ui;

use wow_ui_sim::lua_api::WowLuaEnv;

fn panel_env() -> WowLuaEnv {
    let env = wrath_full_ui::load_original_wrath_startup();
    env.exec(
        "PanelErrors = {}; seterrorhandler(function(e) PanelErrors[#PanelErrors+1] = tostring(e) end)",
    )
    .unwrap();
    env
}

fn run(env: &WowLuaEnv, source: &str) {
    env.exec(source).expect("panel actions and assertions");
    let errors: String = env
        .eval(r"return table.concat(PanelErrors, '\n')")
        .unwrap();
    assert!(errors.is_empty(), "{errors}");
}

#[test]
fn quest_log_lists_zones_selects_quests_and_collapses_headers() {
    let env = panel_env();
    run(
        &env,
        r#"
        ShowUIPanel(QuestLogFrame)
        local rows, quests = GetNumQuestLogEntries()
        assert(rows == 7 and quests == 4, rows .. "/" .. quests)
        assert(QuestLogScrollFrameButton1:GetText() == "Dun Morogh")
        assert(QuestLogScrollFrameButton2:GetText() == "  The Lost Expedition")
        assert(QuestLogScrollFrameButton2.tag:GetText() == "(" .. "Group" .. ")")
        assert(QuestLogScrollFrameButton4.tag:GetText() == "(" .. COMPLETE .. ")")
        assert(QuestLogScrollFrameButton7.tag:GetText() == "(" .. DAILY .. ")")

        QuestLogScrollFrameButton2:Click()
        assert(GetQuestLogSelection() == 2)
        assert(QuestInfoItem1Name:GetText() == "Linen Cloth", QuestInfoItem1Name:GetText())
        assert(QuestInfoItem2Name:GetText() == "Lesser Healing Potion")
        assert(GetQuestLogItemLink("choice", 1):find("item:2589:", 1, true))
        assert(GetQuestLink(2) == "|cffffff00|Hquest:80000:80|h[The Lost Expedition]|h|r")

        QuestLogScrollFrameButton1:Click()
        assert(GetNumQuestLogEntries() == 6)
        assert(QuestLogScrollFrameButton2:GetText() == "Elwynn Forest")
        QuestLogScrollFrameButton1:Click()
        assert(GetNumQuestLogEntries() == 7)

        QuestLogScrollFrameButton4:Click()
        assert(GetQuestLogRewardMoney() == 1500)
        "#,
    );
}

#[test]
fn tracked_quest_keeps_its_index_when_its_zone_collapses() {
    let env = panel_env();
    run(
        &env,
        r#"
        ShowUIPanel(QuestLogFrame)
        QuestLogScrollFrameButton4:Click()
        QuestLogFrameTrackButton:Click()
        assert(IsQuestWatched(4) == 1 and GetQuestIndexForWatch(1) == 4)

        CollapseQuestHeader(3)
        assert(GetQuestIndexForWatch(1) == 7)
        assert(GetQuestLogTitle(7) == "Defending the Gates")
        ExpandQuestHeader(GetQuestSortIndex(7))
        assert(GetQuestIndexForWatch(1) == 4)
        "#,
    );
}

#[test]
fn quest_timer_reaches_the_watch_frame() {
    let env = panel_env();
    run(
        &env,
        r#"
        A_Admin.SetQuestTimer(90001, 1800)
        local seconds = GetQuestTimers()
        assert(seconds > 1790 and seconds <= 1800)
        assert(GetQuestIndexForTimer(1) == 6)
        WatchFrame_Update()
        assert(WATCHFRAME_NUM_TIMERS == 1)
        SelectQuestLogEntry(6)
        assert(GetQuestLogTimeLeft() > 1790)
        SelectQuestLogEntry(2)
        assert(GetQuestLogTimeLeft() == nil)
        "#,
    );
}

#[test]
fn share_map_and_decline_use_the_quest_state() {
    let env = panel_env();
    run(
        &env,
        r#"
        A_Admin.SetPartySize(3)
        SelectQuestLogEntry(2)
        assert(GetQuestLogPushable() == 1)
        SelectQuestLogEntry(6)
        assert(GetQuestLogPushable() == nil)
        local area, floor = GetQuestWorldMapAreaID(80000)
        assert(area == 27 and floor == 0)

        A_Admin.OpenQuestNpc()
        GossipTitleButton1:Click()
        assert(QuestFrame:IsShown())
        QuestFrameDeclineButton:Click()
        assert(not QuestFrame:IsShown())
        "#,
    );
}
