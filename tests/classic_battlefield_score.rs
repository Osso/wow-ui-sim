//! The stock battleground score window of Wrath, Mists, Era and Anniversary (`WorldStateFrame.lua`).
#![cfg(not(modern_retail_api))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

/// A part of a player row: the later windows keep it in a field, 3.3.5 only has global names.
#[cfg(not(feature = "client-wrath"))]
const CELL: &str = r#"
    function Cell(index, part)
        local row = _G["WorldStateScoreButton" .. index]
        if part == "name" then return row.name.text end
        return row[part]
    end
    function NameButton(index) return _G["WorldStateScoreButton" .. index].name end
"#;
#[cfg(feature = "client-wrath")]
const CELL: &str = r#"
    local NAMES = { name = "NameText", killingBlows = "KillingBlows", deaths = "Deaths",
        honorableKills = "HonorableKills", damageDone = "Damage" }
    function Cell(index, part) return _G["WorldStateScoreButton" .. index .. NAMES[part]] end
    function NameButton(index) return _G["WorldStateScoreButton" .. index .. "Name"] end
"#;

/// Two players of the Horde and one of the Alliance in Warsong Gulch. `Rows()` lists the names in
/// the window from top to bottom.
const MATCH: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetBattlefieldScoreboard([[{
        "stage": 3,
        "teams": [{"size": 2}, {"size": 1}],
        "statColumns": [
            {"pvpStatID": 1, "name": "Flag Captures", "tooltip": "Flags captured",
             "icon": "Interface\\WorldStateFrame\\ColumnIcon-FlagCapture"},
            {"pvpStatID": 2, "name": "Flag Returns"}
        ],
        "scores": [
            {"name": "Brakka", "faction": 0, "rank": 5, "killingBlows": 2, "honorableKills": 11,
             "deaths": 3, "honorGained": 1200, "raceName": "Orc", "className": "Warrior",
             "classToken": "WARRIOR", "damageDone": 500, "healingDone": 20,
             "stats": [{"pvpStatID": 1, "pvpStatValue": 3}]},
            {"name": "Aster", "faction": 1, "rank": 14, "killingBlows": 7, "honorableKills": 9,
             "deaths": 1, "honorGained": 800, "raceName": "Human", "className": "Mage",
             "classToken": "MAGE", "damageDone": 900, "healingDone": 0,
             "stats": [{"pvpStatID": 2, "pvpStatValue": 4}]},
            {"name": "Zul", "faction": 0, "killingBlows": 4, "honorableKills": 10,
             "deaths": 2, "honorGained": 1000, "raceName": "Troll", "className": "Priest",
             "classToken": "PRIEST", "damageDone": 100, "healingDone": 700,
             "stats": [{"pvpStatID": 2, "pvpStatValue": 1}]}
        ]
    }]])
    function Rows()
        local names = {}
        for i = 1, 5 do
            local row = _G["WorldStateScoreButton" .. i]
            if row:IsShown() then table.insert(names, Cell(i, "name"):GetText()) end
        end
        return table.concat(names, " ")
    end
    -- A font string stores the chosen plural word of a `|4` code.
    function AssertPlayerCount(expected)
        local text = UIParent:CreateFontString(nil, "ARTWORK", "GameFontNormal")
        text:SetText(expected)
        local shown = WorldStateScorePlayerCount:GetText()
        assert(shown == text:GetText(), shown)
    end
    function AssertRows(expected)
        assert(Rows() == expected, expected .. " expected, not " .. Rows())
    end
"#;

fn env_in_battleground() -> WowLuaEnv {
    let env = classic_env();
    env.exec(CELL).expect("names of the row parts");
    env.exec(MATCH).expect("scores of the match");
    env.exec(
        r#"
        A_Admin.SetBattlefieldActiveQueue(1, "Warsong Gulch", 120000)
        -- The Wrath window opens only after the minimap button has read the new status.
        A_Admin.FireEvent("UPDATE_BATTLEFIELD_STATUS", 1)
        ToggleWorldStateScoreFrame()
        assert(WorldStateScoreFrame:IsShown(), "the window opens inside a battleground")
        "#,
    )
    .expect("open the score window");
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua)
        .unwrap_or_else(|error| panic!("{lua}\n{error}"));
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn the_window_stays_closed_outside_a_battleground() {
    let env = classic_env();
    run(
        &env,
        "assert(not InActiveBattlefield()); ToggleWorldStateScoreFrame(); assert(not WorldStateScoreFrame:IsShown())",
    );
}

#[test]
fn the_window_shows_players_columns_and_team_sizes() {
    let env = env_in_battleground();
    run(
        &env,
        r#"
        AssertRows("Brakka Aster Zul")
        assert(Cell(1, "killingBlows"):GetText() == "2" and Cell(1, "honorableKills"):GetText() == "11")
        assert(Cell(1, "deaths"):GetText() == "3" and Cell(1, "damageDone"):GetText() == "500")
        assert(NameButton(1).tooltip == "Orc Warrior")
        assert(WorldStateScoreColumn1Text:GetText() == "Flag Captures")
        assert(WorldStateScoreColumn1.tooltip == "Flags captured")
        assert(WorldStateScoreColumn2:IsShown() and not WorldStateScoreColumn3:IsShown())
        assert(WorldStateScoreButton1Column1Icon:IsShown(), "a flag capture has the icon of the faction")
        assert(not WorldStateScoreButton2Column1Icon:IsShown(), "no capture, no icon")
        assert(WorldStateScoreButton1Column2Text:GetText() == "0")
        assert(WorldStateScoreButton2Column2Text:GetText() == "4")
        AssertPlayerCount(PLAYER_COUNT_ALLIANCE:format(1) .. " / " .. PLAYER_COUNT_HORDE:format(2))
        "#,
    );
}

/// Vanilla `WorldStateFrame.lua:220` gives the rank of the row to `GetPVPRankInfo`.
#[cfg(feature = "client-era")]
#[test]
fn the_window_shows_the_rank_badge() {
    run(
        &env_in_battleground(),
        r#"
        local scout, captain = WorldStateScoreButton1.rankButton, WorldStateScoreButton2.rankButton
        assert(scout:IsShown() and scout.tooltip == "Scout")
        assert(captain:IsShown() and captain.tooltip == "Lieutenant Commander")
        assert(not WorldStateScoreButton3.rankButton:IsShown(), "no rank, no badge")
        "#,
    );
}

#[test]
fn the_tabs_select_a_faction() {
    let env = env_in_battleground();
    for (tab, rows) in [(2, "Aster"), (3, "Brakka Zul"), (1, "Brakka Aster Zul")] {
        run(
            &env,
            &format!("WorldStateScoreFrameTab{tab}:Click(); AssertRows('{rows}')"),
        );
    }
}

/// The first click sorts from high to low, the second one from low to high. VERIFIED (R88h174):
/// a new list already sorts by killing blows from high to low, so that header starts with the other.
#[test]
fn the_column_headers_sort_the_players() {
    let env = env_in_battleground();
    for (header, first, second) in [
        ("FrameKB", "Brakka Zul Aster", "Aster Zul Brakka"),
        ("FrameHonorGained", "Brakka Zul Aster", "Aster Zul Brakka"),
        ("Column2", "Aster Zul Brakka", "Brakka Zul Aster"),
    ] {
        run(
            &env,
            &format!(
                "local header = WorldStateScore{header}
                 header:Click(); AssertRows('{first}')
                 header:Click(); AssertRows('{second}')"
            ),
        );
    }
}

#[test]
fn new_scores_and_the_winner_reach_the_open_window() {
    let env = env_in_battleground();
    run(
        &env,
        r#"
        assert(not WorldStateScoreWinnerFrame:IsShown())
        A_Admin.SetBattlefieldWinner(0)
        A_Admin.SetBattlefieldScoreboard([[{"stage": 5, "teams": [{"size": 1}, {}],
            "scores": [{"name": "Zul", "faction": 0, "classToken": "PRIEST"}]}]])
        A_Admin.AdvanceTime(6) -- the window asks the server on each frame, at most each 5 s
        AssertRows("Zul")
        assert(WorldStateScoreWinnerFrameText:GetText() == VICTORY_TEXT0)
        AssertPlayerCount(PLAYER_COUNT_HORDE:format(1))
        "#,
    );
}
