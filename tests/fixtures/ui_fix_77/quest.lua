A_Admin.ClearBags()
A_Admin.AddBagItem(0,3,id,1)
A_Admin.SetQuestLogEntry(880001,'Audit Supplies',false)
local index = assert(C_QuestLog.GetLogIndexForQuestID(880001))
A_Admin.SetQuestLogSpecialItem(index,id)
C_QuestLog.AddQuestWatch(880001)
A_Admin.FireEvent('QUEST_LOG_UPDATE')
tick()
OpenBackpack(); tick()
local bag = bagbutton(3)
local link = assert(C_Container.GetContainerItemLink(0,3))
assert(bag.icon:GetTexture() == icon, 'backpack icon control')
SetModifiedClick('CHATLINK','SHIFT')
SetModifiedClick('SPLITSTACK','CTRL')
local function insertLink(button)
    ChatFrameUtil.OpenChat('',ChatFrame1); tick()
    local edit = assert(ChatFrameUtil.GetActiveWindow())
    edit:SetText('Audit ')
    A_Admin.SetShiftKeyDown(true)
    button:Click('LeftButton')
    A_Admin.SetShiftKeyDown(false); tick()
    return edit:GetText()
end
assert(insertLink(bag):find(link,1,true), 'backpack link control')
CloseBackpack(); tick()
local b = EnumerateFrames()
while b do
    if b:IsVisible() and b.OnClick == QuestObjectiveItemButtonMixin.OnClick and b:GetAttribute('questLogIndex') == index then break end
    b = EnumerateFrames(b)
end
assert(b and b:IsVisible(), 'tracker item button missing')
A_Admin.SetMouseOverFrame(b)
b:GetScript('OnEnter')(b,true); tick()
assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText() == name, 'tracker tooltip control')
if output == 'icon' then
    assert(b.icon:GetTexture() == icon, 'tracker icon mismatch: '..tostring(b.icon:GetTexture()))
else
    assert(insertLink(b):find(link,1,true), 'tracker Shift-click did not insert bag link')
end
