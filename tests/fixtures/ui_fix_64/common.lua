if not clockReady then A_Admin.SetManualClock(100) end
local function tick() A_Admin.AdvanceTime(.4) end
local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end
tick()
local function reset(t) t:Hide(); t:ClearHandlerInfo(); t:ClearLines() end
local function title(t, expected)
    assert(t:IsVisible() and t:NumLines()>0, 'blank tooltip for '..expected)
    assert(t:GetLeftLine(1):GetText()==expected, 'wrong title for '..expected)
end
local function clickLink(link)
    local chat=ChatFrame1
    chat:AddMessage(link)
    reset(ItemRefTooltip)
    chat:GetScript('OnHyperlinkClick')(chat,assert(link:match('|H([^|]+)|h')),link,'LeftButton')
    tick()
end
