local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end
if not clockReady then A_Admin.SetManualClock(100) end
local function tick() A_Admin.AdvanceTime(.4) end
local function findVisible(pred)
    local f=EnumerateFrames()
    while f do
        if f:IsVisible() and f:GetWidth()>0 and f:GetHeight()>0 and pred(f) then return f end
        f=EnumerateFrames(f)
    end
end
local function hover(f)
    assert(f and f:IsVisible() and f:GetScript('OnEnter'))
    GameTooltip:Hide()
    A_Admin.SetMouseOverFrame(f)
    f:GetScript('OnEnter')(f)
    tick()
    assert(GameTooltip:IsVisible(), 'original hover did not show tooltip')
end
local function hasLine(expected)
    for i=1,GameTooltip:NumLines() do
        local line=_G['GameTooltipTextLeft'..i]
        if line and line:GetText() == expected then return true end
    end
    return false
end
