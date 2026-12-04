local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if pop then pop:GetButton2():Click() end
A_Admin.SetManualClock(100)
A_Admin.SetInstanceInfo('Warsong Gulch', 'pvp', 1, 10)
A_Admin.SetPvPMatch({brawl=false, soloShuffle=false, factional=true})
A_Admin.SetBattlefieldScoreboard([[{"stage":5,"arenaFaction":0,"teams":[{"name":"Horde","size":1},{"name":"Alliance","size":2}],"scores":[{"name":"Audit Low","faction":0,"classToken":"WARRIOR","killingBlows":1,"damageDone":125},{"name":"Audit High","faction":1,"classToken":"MAGE","killingBlows":9,"damageDone":725},{"name":"Audit Middle","faction":1,"classToken":"MAGE","killingBlows":4,"damageDone":490}],"showDeaths":true,"affectsRating":false}]])
C_AddOns.LoadAddOn('Blizzard_PVPMatch')
A_Admin.FireEvent('PLAYER_JOINED_PVP_MATCH')
ShowUIPanel(PVPMatchScoreboard)
A_Admin.AdvanceTime(.3)
local b = PVPMatchScoreboard
assert(b:IsVisible())
local function seek(f)
    for _, c in ipairs({f:GetChildren()}) do
        if c.sortType == 'damage' and c:IsVisible() then return c end
        local nested = seek(c)
        if nested then return nested end
    end
end
local header = assert(seek(b.ScrollCategories))
for _, expected in ipairs({'Audit High', 'Audit Low'}) do
    header:Click()
    A_Admin.AdvanceTime(.3)
    assert(C_PvP.GetScoreInfo(1).name == expected)
    assert(C_PvP.GetScoreInfo(2).name == 'Audit Middle')
end
