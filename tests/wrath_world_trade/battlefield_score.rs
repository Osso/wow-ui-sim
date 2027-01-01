use super::{open_env, run};

#[test]
fn the_score_window_shows_players_and_battleground_columns() {
    let env = open_env();
    env.state().borrow_mut().is_active_battlefield = true;
    run(
        &env,
        r#"
        A_Admin.SetBattlefieldScoreboard([[{
            "stage": 3,
            "teams": [{"size": 1}, {"size": 1}],
            "statColumns": [
                {"pvpStatID": 1, "name": "Flag Captures", "tooltip": "Flags captured",
                 "icon": "Interface\\WorldStateFrame\\ColumnIcon-FlagCapture"},
                {"pvpStatID": 2, "name": "Flag Returns"}
            ],
            "scores": [
                {"name": "Brakka", "faction": 0, "killingBlows": 2, "honorableKills": 11,
                 "deaths": 3, "honorGained": 1200, "raceName": "Orc", "className": "Warrior",
                 "classToken": "WARRIOR", "damageDone": 500, "healingDone": 20,
                 "stats": [{"pvpStatID": 1, "pvpStatValue": 3}]},
                {"name": "Aster", "faction": 1, "killingBlows": 7, "honorableKills": 9,
                 "deaths": 1, "honorGained": 800, "raceName": "Human", "className": "Mage",
                 "classToken": "MAGE", "damageDone": 900, "healingDone": 0,
                 "stats": [{"pvpStatID": 2, "pvpStatValue": 4}]}
            ]
        }]])
        ToggleWorldStateScoreFrame()
        assert(WorldStateScoreFrame:IsVisible())
        assert(WorldStateScoreColumn1Text:GetText() == "Flag Captures")
        assert(WorldStateScoreColumn2Text:GetText() == "Flag Returns")
        assert(not WorldStateScoreColumn3:IsShown())
        local expected = {
            {"Brakka", "2", "11", "3", "500", "20", "1200", "x3", "0"},
            {"Aster", "7", "9", "1", "900", "0", "800", nil, "4"},
        }
        local parts = {"NameText", "KillingBlows", "HonorableKills", "Deaths", "Damage", "Healing",
            "HonorGained", "Column1Text", "Column2Text"}
        for row, values in ipairs(expected) do
            for index, part in ipairs(parts) do
                local shown = _G["WorldStateScoreButton" .. row .. part]:GetText()
                assert((shown or "") == (values[index] or ""), part .. row .. " " .. tostring(shown))
            end
        end
        assert(not WorldStateScoreButton3:IsShown())
        "#,
    );
}
