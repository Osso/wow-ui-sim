A_Admin.ClearBags()
A_Admin.EquipItem(16,saved)
A_Admin.AddBagItem(0,1,other,1)
ToggleCharacter('PaperDollFrame'); tick()
local slot=assert(CharacterMainHandSlot)
assert(slot:IsVisible() and GetInventoryItemID('player',16)==saved, 'initial equipment')
local pane=PaperDollFrame.EquipmentManagerPane
PaperDollSidebarTab3:Click(); tick(); assert(pane:IsVisible())
local new
for _,f in ipairs({pane.ScrollBox.ScrollTarget:GetChildren()}) do
 if f:IsVisible() and f:IsObjectType('Button') and not f.setID then new=f; break end
end
assert(new and new:IsEnabled()); new:Click(); tick()
local editor=GearManagerPopupFrame
assert(editor:IsVisible()); editor.BorderBox.IconSelectorEditBox:SetText('Audit Swap'); tick()
assert(editor.BorderBox.OkayButton:IsEnabled()); editor.BorderBox.OkayButton:Click(); tick()
local set=assert(C_EquipmentSet.GetEquipmentSetID('Audit Swap')); assert(not editor:IsVisible())
for _,id in pairs(C_EquipmentSet.GetItemIDs(set)) do if id>0 then A_Admin.SetEquipmentItemLock(id,false) end end
assert(not C_EquipmentSet.EquipmentSetContainsLockedItems(set))
open_bag()
find_bag(1):Click('LeftButton'); assert(GetCursorInfo()=='item')
slot:Click('LeftButton'); tick()
local cur,cursorId=GetCursorInfo(); assert(cur=='item' and cursorId==saved, 'swap failed')
find_bag(1):Click('LeftButton'); tick()
assert(GetInventoryItemID('player',16)==other and C_Container.GetContainerItemID(0,1)==saved and GetCursorInfo()==nil, 'original swap control failed')
local row
for _,b in ipairs({pane.ScrollBox.ScrollTarget:GetChildren()}) do if b:IsVisible() and b.setID==set then row=b; break end end
assert(row and row:IsVisible()); row:Click('LeftButton'); tick()
assert(pane.EquipSet:IsVisible() and pane.EquipSet:IsEnabled(), 'Equip Set disabled'); pane.EquipSet:Click('LeftButton'); tick()
assert(GetInventoryItemID('player', 16) == saved, 'Equip Set did not equip the saved weapon')
local counts = { [saved] = 0, [other] = 0 }
local function count(item)
    if item and counts[item] then counts[item] = counts[item] + 1 end
end
for index = 1, 19 do count(GetInventoryItemID('player', index)) end
for bag = 0, 4 do
    for index = 1, C_Container.GetContainerNumSlots(bag) do
        count(C_Container.GetContainerItemID(bag, index))
    end
end
assert(counts[saved] == 1 and counts[other] == 1,
    ('Equip Set did not preserve owned weapons: saved=%d displaced=%d'):format(counts[saved], counts[other]))
assert(not GetCursorInfo())
local function assert_hover(button, item)
    GameTooltip:Hide()
    GameTooltip:ClearLines()
    GameTooltip:ClearHandlerInfo()
    A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button, true)
    tick()
    assert(GameTooltip:IsVisible() and GameTooltip:GetTooltipData().id == item, 'wrong weapon on hover')
    button:GetScript('OnLeave')(button)
end
assert_hover(slot, saved)
for bag = 0, 4 do
    for index = 1, C_Container.GetContainerNumSlots(bag) do
        if bag == 0 and C_Container.GetContainerItemID(bag, index) == other then
            assert_hover(find_bag(index), other)
            return
        end
    end
end
error('displaced weapon is not visible in backpack')
