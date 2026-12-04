A_Admin.SetManualClock(100)
A_Admin.SetInstanceInfo('Warsong Gulch', 'pvp', 1, 10)
A_Admin.SetPvPMatch({brawl=false, soloShuffle=false, factional=true})
local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if pop then pop:GetButton2():Click() end
assert(C_AddOns.LoadAddOn('Blizzard_PVPMatch'))
