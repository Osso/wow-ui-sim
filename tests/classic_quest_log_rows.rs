//! The quest log rows of Mists, Era and Anniversary come from the quest model.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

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
    let env = crate::classic_bags_bank::classic_env();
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
