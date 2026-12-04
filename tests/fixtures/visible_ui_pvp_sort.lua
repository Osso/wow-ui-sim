A_Admin.SetBattlefieldScoreboard(([[{"stage":%d,"arenaFaction":0,"teams":[{"name":"Horde","size":1},{"name":"Alliance","size":2}],"scores":[{"name":"Audit Low","faction":0,"classToken":"WARRIOR","damageDone":125},{"name":"Audit High","faction":1,"classToken":"MAGE","damageDone":725},{"name":"Audit Middle","faction":1,"classToken":"MAGE","damageDone":490}]}]]):format(stage))
A_Admin.FireEvent('PLAYER_JOINED_PVP_MATCH')
local board = assert(PVPMatchScoreboard)
ShowUIPanel(board)
A_Admin.AdvanceTime(.3)
assert(board:IsVisible() and board.ScrollBox:GetDataProvider():GetSize() == 3)
local function findDamageHeader(frame)
    for _, child in ipairs({frame:GetChildren()}) do
        if child.sortType == 'damage' and child:IsVisible() then return child end
        local match = findDamageHeader(child)
        if match then return match end
    end
end
local header = assert(findDamageHeader(board.ScrollCategories))
for _, expected in ipairs({{'Audit High', 'Audit Middle', 'Audit Low'}, {'Audit Low', 'Audit Middle', 'Audit High'}}) do
    header:Click()
    A_Admin.AdvanceTime(.3)
    assert(board.ScrollBox:GetDataProvider():GetSize() == #expected)
    for i, name in ipairs(expected) do
        assert(C_PvP.GetScoreInfo(i).name == name)
    end
end
A_Admin.SetBattlefieldScoreboard(([[{"stage":%d,"scores":[{"name":"Tied Lower Kills","faction":0,"classToken":"WARRIOR","killingBlows":1,"damageDone":125},{"name":"Tied Higher Kills","faction":0,"classToken":"WARRIOR","killingBlows":4,"damageDone":125}]}]]):format(stage))
A_Admin.AdvanceTime(.3)
header:Click()
A_Admin.AdvanceTime(.3)
assert(C_PvP.GetScoreInfo(1).name == 'Tied Higher Kills')
header:Click()
A_Admin.AdvanceTime(.3)
assert(C_PvP.GetScoreInfo(1).name == 'Tied Higher Kills')
