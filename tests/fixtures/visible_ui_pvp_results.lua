local function scoreboard(stage)
    A_Admin.SetBattlefieldScoreboard(([[{"stage":%d,"arenaFaction":0,"teams":[{"name":"Horde","size":1},{"name":"Alliance","size":2}],"scores":[{"name":"Audit Low","faction":0,"classToken":"WARRIOR","damageDone":125},{"name":"Audit High","faction":1,"classToken":"MAGE","damageDone":725}]}]]):format(stage))
end
local board, results = assert(PVPMatchScoreboard), assert(PVPMatchResults)
local function expected(winner)
    if WOW_PROJECT_ID == WOW_PROJECT_MAINLINE then
        return winner == 0 and PVP_MATCH_VICTORY or PVP_MATCH_DEFEAT
    end
    local alliedWon = (winner == 0) == (UnitFactionGroup('player') == 'Alliance')
    return alliedWon and VICTORY_TEXT1 or VICTORY_TEXT0
end
for _, winner in ipairs({0, 1}) do
    A_Admin.SetBattlefieldWinner(nil)
    scoreboard(3)
    A_Admin.FireEvent('PLAYER_JOINED_PVP_MATCH')
    A_Admin.FireEvent('PVP_MATCH_ACTIVE')
    assert(results:IsEventRegistered('PVP_MATCH_COMPLETE'))
    ShowUIPanel(board)
    A_Admin.AdvanceTime(.3)
    assert(board:IsVisible() and not results:IsVisible())
    A_Admin.SetBattlefieldWinner(winner)
    scoreboard(5)
    A_Admin.FireEvent('PVP_MATCH_COMPLETE')
    A_Admin.AdvanceTime(.3)
    assert(not board:IsVisible() and results:IsVisible())
    assert(results.header:GetText():find(expected(winner), 1, true))
    assert(results.leaveButton:IsVisible() and results.leaveButton:IsEnabled())
    A_Admin.FireEvent('PLAYER_LEAVING_WORLD')
    assert(not results:IsVisible())
end
