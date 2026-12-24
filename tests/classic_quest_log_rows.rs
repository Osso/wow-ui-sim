//! The quest log window of Mists, Era and Anniversary lists the quests of the model.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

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
         assert(rowShown('Defending the Gates'), 'second quest row')",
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
    env.fire_on_update(0.1).unwrap();
    assert_eq!(model(&env), [80_001]);
    assert_eq!(text(&env, "return table.concat(removed, ',')"), "80000");
    assert_eq!(
        text(&env, "return titles()"),
        "Elwynn Forest/Defending the Gates"
    );
    run(
        &env,
        r#"
        QuestLog_Update()
        assert(rowShown('Defending the Gates') and not rowShown('The Lost Expedition'))
        assert(GetQuestLogIndexByID(80001) == 2 and GetQuestLogIndexByID(80000) == 0)
        assert(select(8, GetQuestLogTitle(2)) == 80001)
        SelectQuestLogEntry(2)
        assert(GetQuestLogSelection() == 2 and GetAbandonQuestName() == 'Defending the Gates')
        assert(GetNumQuestWatches() == 1 and GetQuestIndexForWatch(1) == 2)
        "#,
    );
}
