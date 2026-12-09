A_Admin.ClearBags()
for n=1,19 do A_Admin.UnequipItem(n) end
A_Admin.EquipItem(slotIndex,saved)
A_Admin.AddBagItem(0,1,other,1)
ToggleCharacter('PaperDollFrame'); tick()
local slot=assert(_G[slotButton])
assert(slot:IsVisible() and GetInventoryItemID('player',slotIndex)==saved, 'initial equipment')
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
assert(GetInventoryItemID('player',slotIndex)==other and C_Container.GetContainerItemID(0,1)==saved and GetCursorInfo()==nil, 'original swap control failed')
local function expect_availability(inBags, lost)
    local row
    for _, button in ipairs({pane.ScrollBox.ScrollTarget:GetChildren()}) do
        if button:IsVisible() and button.setID == set then row = button; break end
    end
    assert(row, 'saved set row is not visible')
    GameTooltip:Hide(); GameTooltip:ClearLines(); GameTooltip:ClearHandlerInfo()
    A_Admin.SetMouseOverFrame(row)
    row:GetScript('OnEnter')(row, true); tick()
    assert(GameTooltip:IsVisible(), 'equipment-set tooltip is not visible')
    local missing = ITEM_MISSING:format(_G[slotLabel])
    local inventory = ITEMS_IN_INVENTORY:format(1)
    local sawMissing, sawInventory, missingCount = false, false, 0
    for index = 1, GameTooltip:NumLines() do
        local line = GameTooltip:GetLeftLine(index):GetText() or ''
        sawMissing = sawMissing or line == missing
        sawInventory = sawInventory or line == inventory
        if line:match(' missing$') then missingCount = missingCount + 1 end
    end
    assert(sawMissing == (lost == 1), 'saved instance hover: expected ' .. missing)
    assert(sawInventory == (inBags == 1), 'incorrect saved copy inventory line')
    local _, _, _, isEquipped, items, equipped, bags, numLost = C_EquipmentSet.GetEquipmentSetInfo(set)
    assert(not isEquipped and items == 1 and equipped == 0 and bags == inBags and numLost == lost,
        'set row counts disagree with the saved copy availability')
    assert(missingCount == lost, 'empty slots must not be listed as lost')
    assert(GameTooltip:GetRightLine(1):GetText() == ITEMS_VARIABLE_QUANTITY:format(1))
    local red, green, blue = row.text:GetTextColor()
    assert(math.abs(red - RED_FONT_COLOR.r) < .001 and math.abs(green - RED_FONT_COLOR.g) < .001
        and math.abs(blue - RED_FONT_COLOR.b) < .001 and not row.Check:IsShown(), 'the row must mark loss')
    row:GetScript('OnLeave')(row)
end
local function refresh_bag()
    A_Admin.FireEvent('BAG_UPDATE', 0)
    A_Admin.FireEvent('BAG_UPDATE_DELAYED')
    tick()
end
local originalRow
for _, button in ipairs({pane.ScrollBox.ScrollTarget:GetChildren()}) do
    if button:IsVisible() and button.setID == set then originalRow = button; break end
end
assert(originalRow, 'relocated set row is not visible')
A_Admin.SetMouseOverFrame(originalRow)
originalRow:GetScript('OnEnter')(originalRow, true); tick()
assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(2):GetText() == ITEMS_IN_INVENTORY:format(1),
    'original hover does not recognize the moved instance')
originalRow:GetScript('OnLeave')(originalRow)
A_Admin.RemoveBagItem(0, 1); refresh_bag()
expect_availability(0, 1)
A_Admin.AddBagItem(0, 1, saved, 1); refresh_bag()
expect_availability(0, 1)
