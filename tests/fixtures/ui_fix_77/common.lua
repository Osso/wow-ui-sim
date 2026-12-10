A_Admin.SetManualClock(100)
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
local function tick() A_Admin.AdvanceTime(.4) end
local function bagbutton(slot)
    local b = EnumerateFrames()
    while b do
        if b:IsVisible() and b.GetBagID and b:GetBagID() == 0 and b:GetID() == slot then
            return b
        end
        b = EnumerateFrames(b)
    end
    error('visible backpack slot missing')
end
