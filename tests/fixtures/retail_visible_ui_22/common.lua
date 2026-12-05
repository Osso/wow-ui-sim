local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end
if not clockReady then A_Admin.SetManualClock(100) end
local function tick() A_Admin.AdvanceTime(.4) end
local function findFrame(pred)
    local f=EnumerateFrames()
    while f do
        if f:IsVisible() and pred(f) then return f end
        f=EnumerateFrames(f)
    end
end
