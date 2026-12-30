//! The Accept, Decline, Complete and Abandon buttons of the original quest windows
//! of Mists, Era and Anniversary.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

const OFFERED_QUEST: u32 = 80_002;
const LOG_QUEST: u32 = 81_250;

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(script).unwrap();
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

/// The offer panel of the available quest of the multi-quest NPC, with its complete text.
/// The stock panel keeps the Accept button disabled until then (`Classic/QuestFrame.lua:784`).
fn open_offer_panel(env: &WowLuaEnv) {
    run(
        env,
        "SetCVar('instantQuestText', '1') \
         A_Admin.OpenMultiQuestNpc() QuestTitleButton3:Click() \
         assert(QuestFrameDetailPanel:IsShown())",
    );
    env.fire_on_update(0.1).unwrap();
    run(env, "assert(QuestFrameAcceptButton:IsEnabled())");
}

#[test]
fn the_accept_button_adds_the_offered_quest() {
    let env = classic_env();
    open_offer_panel(&env);
    run(
        &env,
        r#"
        assert(not QuestFlagsPVP())
        QuestFrameAcceptButton:Click()
        assert(not QuestFrame:IsShown())
        "#,
    );
    assert!(env.state().borrow().quest_log.contains(&OFFERED_QUEST));
}

#[test]
fn accept_reports_the_log_row_and_the_quest_id() {
    let env = classic_env();
    open_offer_panel(&env);
    run(
        &env,
        r#"
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('QUEST_ACCEPTED')
        listener:SetScript('OnEvent', function(_, _, row, questID)
            accepted = { row, questID }
        end)
        QuestFrameAcceptButton:Click()
        local row, questID = unpack(accepted)
        assert(questID == 80002, tostring(questID))
        assert(select(8, GetQuestLogTitle(row)) == questID, tostring(row))
        "#,
    );
}

/// `trackerShows(text)`: a visible text of the stock quest tracker has this substring.
/// `drawTracker()` draws it as the stock log does after a change of the watches.
/// `logShows(text)`: the same for the stock quest log.
const TRACKER: &str = r#"
    local function shows(frame, text)
        if not frame:IsVisible() then return false end
        for _, region in ipairs({ frame:GetRegions() }) do
            local drawn = region:IsVisible() and region.GetText and region:GetText()
            if drawn and drawn:find(text, 1, true) then return true end
        end
        for _, child in ipairs({ frame:GetChildren() }) do
            if shows(child, text) then return true end
        end
        return false
    end
    function logShows(text)
        return shows(QuestLogFrame, text)
    end
    function trackerShows(text)
        return shows(WatchFrame or QuestWatchFrame, text)
    end
    function drawTracker()
        if WatchFrame then WatchFrame_Update() else QuestWatch_Update() end
    end
"#;

fn tracker_env() -> WowLuaEnv {
    let env = classic_env();
    run(&env, TRACKER);
    run(
        &env,
        "drawTracker() assert(trackerShows('Defending the Gates'))",
    );
    env
}

#[test]
fn the_tracker_is_drawn_again_after_an_accept() {
    let env = tracker_env();
    // A change without an event: only a redraw can show it.
    {
        let mut sim = env.state().borrow_mut();
        let mut entries = sim.quest_log_entries.entries.iter_mut();
        let entry = entries.find(|entry| entry.quest_id == 80_001).unwrap();
        entry.title = "Holding the Gates".into();
    }
    open_offer_panel(&env);
    run(&env, "QuestFrameAcceptButton:Click()");
    env.process_timers().unwrap();
    run(&env, "assert(trackerShows('Holding the Gates'))");
}

#[test]
fn the_tracker_drops_a_turned_in_quest() {
    let env = tracker_env();
    run(
        &env,
        r#"
        A_Admin.OpenMultiQuestNpc()
        QuestTitleButton1:Click()
        QuestFrameCompleteQuestButton:Click()
        assert(not QuestFrame:IsShown())
        "#,
    );
    env.process_timers().unwrap();
    run(
        &env,
        "assert(not trackerShows('Defending the Gates') and GetNumQuestWatches() == 1)",
    );
}

#[test]
fn a_collapsed_log_header_hides_its_quests_until_it_is_expanded() {
    let env = tracker_env();
    run(
        &env,
        r#"
        ShowUIPanel(QuestLogFrame)
        assert(logShows('Defending the Gates'))
        QuestLog_SetSelection(1)
        local rows, quests = GetNumQuestLogEntries()
        assert(rows == 1 and quests == 2, rows)
        assert(select(5, GetQuestLogTitle(1)) == true)
        assert(not logShows('Defending the Gates'))
        -- The watched quest stays in the tracker, at an index after the count.
        drawTracker()
        assert(trackerShows('Defending the Gates'))
        assert(GetQuestSortIndex(GetQuestLogIndexByID(80001)) == 1)
        QuestLog_SetSelection(1)
        assert(GetNumQuestLogEntries() == 3 and logShows('Defending the Gates'))
        CollapseQuestHeader(0)
        assert(GetNumQuestLogEntries() == 1)
        ExpandQuestHeader(0)
        assert(GetNumQuestLogEntries() == 3)
        "#,
    );
}

#[test]
fn a_removed_watch_leaves_the_tracker_until_it_is_added_again() {
    let env = tracker_env();
    run(
        &env,
        r#"
        local changes = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('QUEST_WATCH_LIST_CHANGED')
        listener:SetScript('OnEvent', function(_, _, questID, added)
            changes[#changes + 1] = questID .. ':' .. tostring(added)
        end)
        local row = GetQuestLogIndexByID(80001)
        RemoveQuestWatch(row)
        RemoveQuestWatch(row)
        assert(not IsQuestWatched(row) and GetNumQuestWatches() == 1)
        drawTracker()
        assert(not trackerShows('Defending the Gates'))
        AddQuestWatch(row)
        AddQuestWatch(row)
        assert(IsQuestWatched(row) and GetNumQuestWatches() == 2)
        drawTracker()
        assert(trackerShows('Defending the Gates'))
        C_QuestLog.RemoveQuestWatch(80001)
        C_QuestLog.AddQuestWatch(80001)
        local seen = table.concat(changes, ' ')
        assert(seen == '80001:false 80001:true 80001:false 80001:true', seen)
        "#,
    );
}

#[test]
fn a_pvp_quest_is_confirmed_before_it_is_added() {
    let env = classic_env();
    run(
        &env,
        &format!("A_Admin.SetQuestRecordFlags({OFFERED_QUEST}, 8192)"),
    );
    open_offer_panel(&env);
    run(
        &env,
        r#"
        assert(QuestFlagsPVP())
        QuestFrameAcceptButton:Click()
        "#,
    );
    // The stock button asks only from Wrath of the Lich King on.
    let asks = cfg!(feature = "client-mists");
    assert_eq!(
        env.state().borrow().quest_log.contains(&OFFERED_QUEST),
        !asks
    );
    if asks {
        run(
            &env,
            "local popup = StaticPopup_FindVisible('CONFIRM_ACCEPT_PVP_QUEST') \
             popup:GetButton1():Click()",
        );
    }
    assert!(env.state().borrow().quest_log.contains(&OFFERED_QUEST));
}

#[test]
fn the_decline_button_drops_the_offer() {
    let env = classic_env();
    open_offer_panel(&env);
    run(&env, "QuestFrameDeclineButton:Click()");
    // Mists hides the frame, which calls CloseQuest. Era and Anniversary call
    // DeclineQuest and wait for the server answer.
    if cfg!(not(feature = "client-mists")) {
        run(&env, "assert(QuestFrameDetailPanel:IsShown())");
        env.fire_on_update(0.1).unwrap();
        run(
            &env,
            "assert(QuestFrameGreetingPanel:IsShown() and not QuestFrameDetailPanel:IsShown())",
        );
    } else {
        run(&env, "assert(not QuestFrame:IsShown())");
    }
    let sim = env.state().borrow();
    assert!(sim.pending_quest_offer.is_none());
    assert!(!sim.quest_log.contains(&OFFERED_QUEST));
}

/// The log abandon button, then the given button of its confirmation popup.
fn click_abandon(env: &WowLuaEnv, popup_button: u8) {
    run(
        env,
        &format!(
            r#"
            QuestLogFrameAbandonButton:Enable()
            QuestLogFrameAbandonButton:Click()
            local popup = StaticPopup_FindVisible('ABANDON_QUEST')
            assert(popup, 'no abandon popup')
            popup:GetButton{popup_button}():Click()
            "#
        ),
    );
}

#[test]
fn the_abandon_button_removes_the_quest_only_after_the_confirmation() {
    let env = classic_env();
    run(
        &env,
        &format!("A_Admin.SetQuestLogEntry({LOG_QUEST}, 'Supplied task', false)"),
    );
    env.state().borrow_mut().selected_quest_log_id = Some(LOG_QUEST);
    let listed = || {
        let sim = env.state().borrow();
        let mut rows = sim.quest_log_entries.entries.iter();
        rows.any(|row| row.quest_id == LOG_QUEST as i32)
    };

    click_abandon(&env, 2);
    assert!(listed(), "No keeps the quest");

    click_abandon(&env, 1);
    assert!(!listed(), "Yes removes the quest");
}

/// The Mists tracker shows the usable item of a watched quest; a click uses the carried item.
#[cfg(feature = "client-mists")]
#[test]
fn the_tracker_button_uses_the_quest_item() {
    let env = tracker_env();
    run(
        &env,
        r#"
        A_Admin.SetManualClock(100)
        local HEARTHSTONE = 6948
        assert(C_Item.GetItemCount(HEARTHSTONE) > 0)
        local row = GetQuestIndexForWatch(1)
        A_Admin.SetQuestLogSpecialItem(row, HEARTHSTONE)
        drawTracker()
        local button = WatchFrameItem1
        assert(button:IsVisible() and button:GetID() == row)
        assert(WatchFrameItem1IconTexture:GetTexture() == C_Item.GetItemIconByID(HEARTHSTONE))
        A_Admin.AdvanceTime(.3)
        assert(not WatchFrameItem1HotKey:IsShown(), 'no range is known')
        assert(not UnitCastingInfo('player'))
        button:Click('LeftButton')
        assert(UnitCastingInfo('player') == C_Item.GetItemSpell(HEARTHSTONE), 'the item is used')
        "#,
    );
}
