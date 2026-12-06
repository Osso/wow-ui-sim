ToggleWorldMap()
for i=1,3 do A_Admin.AdvanceTime(.3) end
WorldMapFrame:SetMapID(auditMap)
for i=1,3 do A_Admin.AdvanceTime(.3) end
local function contains(text)
    for i=1,GameTooltip:NumLines() do
        local line=_G['GameTooltipTextLeft'..i]:GetText()
        if line and line:find(text,1,true) then return true end
    end
    return false
end
for i,id in ipairs(auditQuestIDs) do
    local pin
    for p in WorldMapFrame:EnumeratePinsByTemplate('QuestPinTemplate') do
        if p:IsVisible() and p.questID==id then pin=p; break end
    end
    assert(pin and pin:IsEnabled() and pin:GetStyle()==POIButtonUtil.Style.QuestInProgress,'in-progress pin '..id)
    A_Admin.SetMouseOverFrame(pin)
    pin:GetScript('OnEnter')(pin)
    assert(GameTooltip:IsVisible() and GameTooltip:IsOwned(pin),'tooltip absent '..id)
    assert(contains(C_QuestLog.GetTitleForQuestID(id)), 'missing title '..id)
    assert(contains(auditQuestText[i]),'missing objective '..id)
    pin:GetScript('OnLeave')(pin)
end
