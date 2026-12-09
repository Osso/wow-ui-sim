A_Admin.SetManualClock(100)
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
local function tick(seconds) A_Admin.AdvanceTime(seconds or .4) end
tick()
