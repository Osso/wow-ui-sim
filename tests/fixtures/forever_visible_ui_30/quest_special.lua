local function tick() A_Admin.AdvanceTime(.4) end
local function find(pred)
    local f = EnumerateFrames()
    while f do
        if f:IsVisible() and pred(f) then return f end
        f = EnumerateFrames(f)
    end
    error('visible original button missing')
end
local function hover(button)
    GameTooltip:Hide(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button, true); tick()
    assert(GameTooltip:IsVisible(), 'missing tooltip for '..title)
    assert(GameTooltip:NumLines() >= 3)
    assert(GameTooltip:GetLeftLine(1):GetText() == title)
end
A_Admin.SetQuestLogEntry(880001, 'Audit Supply Signal', false)
local index = assert(C_QuestLog.GetLogIndexForQuestID(880001))
-- Only one eligible instance is supplied; native choice among copies is unknown.
for bag = 0, 4 do
    for slot = 1, C_Container.GetContainerNumSlots(bag) do
        if C_Container.GetContainerItemID(bag, slot) == id then A_Admin.RemoveBagItem(bag, slot) end
    end
end
A_Admin.AddBagItem(0, 3, id, 1)
A_Admin.SetQuestLogSpecialItem(index, id)
C_QuestLog.AddQuestWatch(880001)
A_Admin.FireEvent('QUEST_LOG_UPDATE'); tick()
-- Retail projects the owned link and icon file texture; Forever keeps
-- the legacy (link, itemID) shape. The container link is the model
-- hyperlink both paths must agree with.
local link, item = GetQuestLogSpecialItemInfo(index)
local bagLink = C_Container.GetContainerItemLink(0, 3)
assert(C_Container.GetContainerItemID(0, 3) == id)
assert(bagLink and bagLink:find(title, 1, true))
if WOW_PROJECT_ID == WOW_PROJECT_MAINLINE then
    assert(link == bagLink, 'quest item link differs from owned bag link')
    assert(item == C_Item.GetItemIconByID(id), 'quest item texture differs from catalog icon')
else
    assert(item == id and link == nil, 'legacy quest item info shape changed')
end
OpenAllBags(); tick()
hover(find(function(f)
    return f.GetBagID and f.GetItemLocation and f:GetBagID() == 0 and f:GetID() == 3
end))
CloseAllBags(); tick()
local button = find(function(f)
    return f.OnClick == QuestObjectiveItemButtonMixin.OnClick and f:GetAttribute('questLogIndex') == index
end)
hover(button)
local data = C_TooltipInfo.GetQuestLogSpecialItem(index)
assert(data and data.id == id and data.lines[1].leftText == title)
-- R88h183 Retail 70688 / Forever 70707: catalog data alone cannot produce a quest result.
assert(data.guid == C_TooltipInfo.GetBagItem(0, 3).guid)
A_Admin.RemoveBagItem(0, 3)
assert(C_TooltipInfo.GetItemByID(id).id == id)
assert(C_TooltipInfo.GetQuestLogSpecialItem(index) == nil)
GameTooltip:Hide(); GameTooltip:ClearLines()
button:GetScript('OnEnter')(button, true); tick()
assert(not GameTooltip:IsVisible() or GameTooltip:NumLines() == 0)
A_Admin.SetQuestLogSpecialItem(index, nil)
assert(select('#', C_TooltipInfo.GetQuestLogSpecialItem(index)) == 0)
