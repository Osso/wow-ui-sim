local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end
if not clockReady then A_Admin.SetManualClock(100) end
local function tick() A_Admin.AdvanceTime(.4) end
local function findFrame(pred)
    local frame=EnumerateFrames()
    while frame do
        if frame:IsVisible() and pred(frame) then return frame end
        frame=EnumerateFrames(frame)
    end
end
local function row(label)
    local r=assert(findFrame(function(b) return b.fontString and b.fontString:GetText()==label and b:IsObjectType('Button') and b.GetElementDescription end),label)
    assert(r:IsEnabled()); return r
end
