//! The quest log rows of Mists, Era and Anniversary come from the quest model.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

const SUPPLY: &str = r#"
    A_Admin.SetQuestLogEntry(990001, 'Supplied Errand', false)
    A_Admin.SetQuestObjectives(990001, {
        { text = 'Parcels carried: 1/3', type = 'item', finished = false,
          numFulfilled = 1, numRequired = 3 },
    })

    function rowOf(questID)
        for row = 1, GetNumQuestLogEntries() do
            if select(8, GetQuestLogTitle(row)) == questID then return row end
        end
    end
"#;

fn env_with_supplied_quest() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    env.exec(SUPPLY).expect("supply a quest");
    env
}

#[test]
fn a_supplied_quest_has_a_row_with_its_details() {
    let env = env_with_supplied_quest();
    env.exec(
        r#"
        local rows, quests = GetNumQuestLogEntries()
        assert(rows == quests + 1, rows)
        local _, _, _, isHeader = GetQuestLogTitle(1)
        assert(isHeader, 'header row')

        local row = rowOf(990001)
        assert(row == rows, row)
        local title, level, _, header, _, complete = GetQuestLogTitle(row)
        assert(title == 'Supplied Errand' and level > 0 and not header and not complete)
        assert(GetNumQuestLeaderBoards(row) == 1)
        local text, kind, finished = GetQuestLogLeaderBoard(1, row)
        assert(text == 'Parcels carried: 1/3' and kind == 'item' and not finished)

        A_Admin.SetQuestLogEntry(990001, 'Supplied Errand', true)
        assert(select(6, GetQuestLogTitle(row)), 'complete')
    "#,
    )
    .expect("the row reads the model");
}

#[test]
fn selection_follows_the_quest_and_abandoning_removes_its_row() {
    let env = env_with_supplied_quest();
    env.exec(
        r#"
        SelectQuestLogEntry(rowOf(990001))
        local before, rows = GetQuestLogSelection(), GetNumQuestLogEntries()
        assert(before == rowOf(990001))
        local first = select(8, GetQuestLogTitle(2))

        SelectQuestLogEntry(2)
        SetAbandonQuest()
        SelectQuestLogEntry(before)
        AbandonQuest()

        assert(GetNumQuestLogEntries() == rows - 1)
        assert(rowOf(first) == nil, 'abandoned quest keeps no row')
        assert(GetQuestLogSelection() == before - 1, GetQuestLogSelection())
        assert(GetQuestLogSelection() == rowOf(990001))

        SetAbandonQuest()
        AbandonQuest()
        assert(rowOf(990001) == nil and GetQuestLogSelection() == 0)
    "#,
    )
    .expect("rows move and the selection stays with its quest");
}

/// The stock Mists map collapses a header that is not on the map at world entry
/// (`Wrath/QuestMapFrame.lua:366`), and the stock log writes the ID before the title
/// when `displayQuestID` is true (`Cata/QuestLogFrame.lua:250`).
#[test]
fn the_first_open_after_world_entry_shows_every_quest_by_its_title() {
    let env = classic_env();
    env.exec(
        r#"
        ShowUIPanel(QuestLogFrame)
        local rows, quests = GetNumQuestLogEntries()
        assert(rows == quests + 1 and quests == 2, rows)
        local buttons = QuestLogListScrollFrame.buttons
        for row = 2, rows do
            local button = buttons and buttons[row] or _G['QuestLogTitle' .. row]
            assert(button:IsVisible(), 'row ' .. row)
            assert(button:GetText() == '  ' .. GetQuestLogTitle(row), button:GetText())
        end
    "#,
    )
    .expect("the log lists its quests");
}

// The quest log window, its tracker and its abandon button.

const HELPERS: &str = r#"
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
    function rowShown(title)
        local index = 1
        while true do
            local row = QuestLogListScrollFrame and QuestLogListScrollFrame.buttons
            row = row and row[index] or _G['QuestLogTitle' .. index]
            if not row then return false end
            if shows(row, title) then return true end
            index = index + 1
        end
    end
    function tracked(title)
        return shows(WatchFrame or QuestWatchFrame, title)
    end
    function titles()
        local names = {}
        for row = 1, (GetNumQuestLogEntries()) do names[row] = tostring((GetQuestLogTitle(row))) end
        return table.concat(names, '/')
    end
    removed = {}
    local listener = CreateFrame('Frame')
    listener:RegisterEvent('QUEST_REMOVED')
    listener:SetScript('OnEvent', function(_, _, questID) table.insert(removed, questID) end)
"#;

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(script).unwrap();
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

fn model(env: &WowLuaEnv) -> Vec<i32> {
    let sim = env.state().borrow();
    let entries = sim.quest_log_entries.entries.iter();
    entries.map(|entry| entry.quest_id).collect()
}

fn text(env: &WowLuaEnv, script: &str) -> String {
    env.eval(script).unwrap()
}

fn assert_both_quests_listed(env: &WowLuaEnv) {
    run(
        env,
        "assert(QuestLogFrame:IsShown()) \
         assert(rowShown('The Lost Expedition'), 'first quest row') \
         assert(rowShown('Defending the Gates'), 'second quest row') \
         assert(not rowShown('Supply Run'), 'an offered quest is not in the log') \
         assert(tracked('The Lost Expedition'), 'first tracked quest') \
         assert(tracked('Defending the Gates'), 'second tracked quest') \
         assert(not tracked('Supply Run'), 'an offered quest is not tracked')",
    );
    assert_eq!(
        text(env, "return titles()"),
        "Elwynn Forest/The Lost Expedition/Defending the Gates"
    );
    let quests: i32 = env
        .eval("return (select(2, GetNumQuestLogEntries()))")
        .unwrap();
    assert_eq!(quests, 2);
    assert_eq!(model(env), [80_000, 80_001]);
}

/// The log abandon button, then the given button of its confirmation popup.
fn click_abandon(env: &WowLuaEnv, popup_button: u8) {
    run(
        env,
        &format!(
            r#"
            assert(QuestLogFrameAbandonButton:IsEnabled())
            QuestLogFrameAbandonButton:Click()
            local popup = StaticPopup_FindVisible('ABANDON_QUEST')
            assert(popup, 'no abandon popup')
            popup:GetButton{popup_button}():Click()
            "#
        ),
    );
}

#[test]
fn opening_the_log_again_keeps_both_quests() {
    let env = classic_env();
    run(&env, HELPERS);
    run(&env, "ToggleQuestLog()");
    assert_both_quests_listed(&env);
    run(&env, "ToggleQuestLog() assert(not QuestLogFrame:IsShown())");
    run(&env, "ToggleQuestLog()");
    assert_both_quests_listed(&env);
    assert_eq!(text(&env, "return table.concat(removed, ',')"), "");
}

#[test]
fn the_confirmed_abandon_button_removes_exactly_the_selected_quest() {
    let env = classic_env();
    run(&env, HELPERS);
    run(&env, "ToggleQuestLog() QuestLog_SetSelection(2)");
    click_abandon(&env, 2);
    assert_both_quests_listed(&env);

    click_abandon(&env, 1);
    // The queued QUEST_LOG_UPDATE draws the window and the tracker again.
    env.process_timers().unwrap();
    assert_eq!(model(&env), [80_001]);
    assert_eq!(text(&env, "return table.concat(removed, ',')"), "80000");
    assert_eq!(
        text(&env, "return titles()"),
        "Elwynn Forest/Defending the Gates"
    );
    run(
        &env,
        r#"
        assert(rowShown('Defending the Gates') and not rowShown('The Lost Expedition'))
        assert(tracked('Defending the Gates') and not tracked('The Lost Expedition'))
        assert(GetQuestLogIndexByID(80001) == 2 and GetQuestLogIndexByID(80000) == 0)
        assert(select(8, GetQuestLogTitle(2)) == 80001)
        SelectQuestLogEntry(2)
        assert(GetQuestLogSelection() == 2)
        assert(GetNumQuestWatches() == 1 and GetQuestIndexForWatch(1) == 2)
        "#,
    );
    let names_the_quest = "assert(GetAbandonQuestName() == 'Defending the Gates')";
    if cfg!(feature = "client-mists") {
        run(&env, names_the_quest);
    }
    run(&env, &format!("SetAbandonQuest() {names_the_quest}"));
}

#[test]
fn an_accepted_offer_of_the_catalogue_is_listed() {
    let env = classic_env();
    run(&env, HELPERS);
    run(
        &env,
        "SetCVar('instantQuestText', '1') \
         A_Admin.OpenQuestNpc(80002, 'Supply Run') \
         C_GossipInfo.SelectAvailableQuest(80002)",
    );
    env.fire_on_update(0.1).unwrap();
    run(&env, "QuestFrameAcceptButton:Click()");
    env.process_timers().unwrap();
    assert_eq!(model(&env), [80_000, 80_001, 80_002]);
    assert_eq!(
        text(&env, "return titles()"),
        "Elwynn Forest/The Lost Expedition/Defending the Gates/Supply Run"
    );
    run(&env, "ToggleQuestLog() assert(rowShown('Supply Run'))");
}

/// The timer window of Era and Anniversary, the tracker of Mists.
#[test]
fn a_timed_quest_shows_its_countdown() {
    let env = classic_env();
    run(&env, HELPERS);
    // Mists has the timer window too, but shows the timers in the tracker.
    let tracker = cfg!(feature = "client-mists");
    run(&env, &format!("TRACKER_SHOWS_TIMERS = {tracker}"));
    run(
        &env,
        r#"
        A_Admin.SetManualClock(100)
        assert(select('#', GetQuestTimers()) == 0 and GetQuestIndexForTimer(1) == 0)
        A_Admin.SetQuestTimer(80001, 90)
        A_Admin.AdvanceTime(30)
        assert(GetQuestTimers() == 60 and GetQuestIndexForTimer(1) == 3)
        SelectQuestLogEntry(3)
        assert(GetQuestLogTimeLeft() == 60)
        SelectQuestLogEntry(2)
        assert(GetQuestLogTimeLeft() == nil)
        if TRACKER_SHOWS_TIMERS then
            WatchFrame_Update()
            assert(WATCHFRAME_NUM_TIMERS == 1 and tracked(' - 1 Min'))
        else
            QuestTimerFrame:Update()
            assert(QuestTimer1:IsVisible() and QuestTimer1Text:GetText() == '1 Min')
            assert(not QuestTimer2:IsShown())
            QuestTimer1:Click()
            assert(QuestLogFrame:IsShown() and GetQuestLogSelection() == 3)
        end
        A_Admin.SetQuestTimer(80001, nil)
        assert(select('#', GetQuestTimers()) == 0)
        "#,
    );
}

/// Mists: the context menu of a tracked quest moves it down.
#[cfg(feature = "client-mists")]
#[test]
fn the_tracker_menu_changes_the_order_of_the_quests() {
    let env = classic_env();
    run(
        &env,
        r#"
        A_Admin.SetManualClock(100)
        WatchFrame_Update()
        local link
        for _, button in ipairs(WATCHFRAME_LINKBUTTONS) do
            if button.type == 'QUEST' and button.index == 1 then link = button end
        end
        assert(link, 'the first tracked quest has a button')
        assert(GetQuestIndexForWatch(1) == 2 and GetQuestIndexForWatch(2) == 3)
        link:Click('RightButton')
        A_Admin.AdvanceTime(.3)
        local down
        for _, row in ipairs({assert(Menu.GetManager():GetOpenMenu()):GetChildren()}) do
            local label = row:IsVisible() and row.fontString and row.fontString:GetText()
            if label == TRACKER_SORT_MANUAL_DOWN then down = row end
        end
        assert(down, 'the menu has the row')
        down:Click()
        assert(GetQuestIndexForWatch(1) == 3 and GetQuestIndexForWatch(2) == 2)
        "#,
    );
}

/// Clean-room answer 551.
#[test]
fn a_row_without_a_quest_has_the_quest_id_zero() {
    let env = env_with_supplied_quest();
    env.exec(
        r#"
        for _, row in ipairs({ 0, 1, GetNumQuestLogEntries() + 1 }) do
            assert(select('#', GetQuestLogTitle(row)) == 17, row)
            assert(select(8, GetQuestLogTitle(row)) == 0, row)
        end
        assert(select('#', GetQuestTagInfo(0)) == 0 and select('#', GetQuestTagInfo(4000000)) == 0)
        for usage, call in pairs({
            ['Usage: GetQuestLogTitle(index)'] = GetQuestLogTitle,
            ['Usage: GetQuestTagInfo(questID)'] = GetQuestTagInfo,
        }) do
            for _, value in ipairs({ false, 'text', {} }) do
                local ok, message = pcall(call, value or nil)
                assert(not ok and message:find(usage, 1, true), message)
            end
        end
    "#,
    )
    .expect("no quest is quest 0");
}

#[cfg(feature = "client-mists")]
#[test]
fn the_detail_window_opens_without_a_selected_quest() {
    let env = classic_env();
    env.exec(
        r#"
        SelectQuestLogEntry(0)
        assert(GetQuestLogSelection() == 0)
        ShowUIPanel(QuestLogDetailFrame)
        assert(QuestLogDetailFrame:IsVisible() and QuestInfoTitleHeader:GetText() == '')
        assert(not QuestInfoQuestType:IsShown())
    "#,
    )
    .expect("the stock window opens");
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}
