#![cfg(feature = "client-wowforever")]

#[test]
fn original_battleground_scoreboard_refreshes_supplied_team_counts_and_rows() {
    crate::common::forever_game_env()
        .exec(SHOW_SCOREBOARD)
        .unwrap();
}

const SHOW_SCOREBOARD: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetInstanceInfo('Warsong Gulch','pvp',1,10)
    A_Admin.SetPvPMatch({brawl=false,soloShuffle=false,factional=true})
    A_Admin.SetBattlefieldScoreboard([[{"stage":3,"teams":[{"name":"Horde","size":1},{"name":"Alliance","size":2}],"scores":[{"name":"Scout One","faction":1,"classToken":"MAGE","killingBlows":3,"damageDone":203}]}]])
    A_Admin.FireEvent('PLAYER_JOINED_PVP_MATCH')
    TogglePVPScoreboardOrResults()
    local board = PVPMatchScoreboard
    assert(board:IsVisible())
    A_Admin.AdvanceTime(0.1)
    assert(board.Tab2:GetText() == PVP_TAB_FILTER_COUNTED:format(FACTION_ALLIANCE, 2))
    assert(board.Tab3:GetText() == PVP_TAB_FILTER_COUNTED:format(FACTION_HORDE, 1))
    local function hasText(frame, expected)
        for _, region in ipairs({frame:GetRegions()}) do
            if region:IsObjectType('FontString') and region:IsVisible() and region:GetText() == expected then return true end
        end
        for _, child in ipairs({frame:GetChildren()}) do
            if hasText(child, expected) then return true end
        end
        return false
    end
    assert(board.ScrollBox:GetDataProvider():GetSize() == 1 and hasText(board.ScrollBox, 'Scout One'))
    A_Admin.SetBattlefieldScoreboard([[{"stage":3,"teams":[{"name":"Horde","size":4},{"name":"Alliance","size":5}],"scores":[{"name":"Scout Two","faction":0,"classToken":"WARRIOR","killingBlows":8,"damageDone":725},{"name":"Scout Three","faction":1,"classToken":"MAGE","killingBlows":5,"damageDone":490}]}]])
    A_Admin.AdvanceTime(0.1)
    assert(board.Tab2:GetText() == PVP_TAB_FILTER_COUNTED:format(FACTION_ALLIANCE, 5))
    assert(board.Tab3:GetText() == PVP_TAB_FILTER_COUNTED:format(FACTION_HORDE, 4))
    assert(board.ScrollBox:GetDataProvider():GetSize() == 2 and hasText(board.ScrollBox, 'Scout Two'))
    assert(not hasText(board.ScrollBox, 'Scout One'))
    board.Tab2:Click('LeftButton')
    assert(board.ScrollBox:GetDataProvider():GetSize() == 1 and hasText(board.ScrollBox, 'Scout Three'))
"#;
