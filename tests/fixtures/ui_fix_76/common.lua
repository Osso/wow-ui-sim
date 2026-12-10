A_Admin.SetManualClock(100)
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
local function tick() A_Admin.AdvanceTime(.4) end
local function openLink(link)
    local frame = ChatFrame1
    frame:AddMessage(link)
    ItemRefTooltip:Hide(); ItemRefTooltip:ClearLines()
    frame:GetScript('OnHyperlinkClick')(frame, assert(link:match('|H([^|]+)|h')), link, 'LeftButton')
    tick()
    assert(ItemRefTooltip:IsVisible())
    return ItemRefTooltip
end
