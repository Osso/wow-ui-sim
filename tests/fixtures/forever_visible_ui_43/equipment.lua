local function tick() A_Admin.AdvanceTime(.4) end
local function newSet(pane, name)
    pane.NewSet:Click(); tick()
    local editor = GearManagerPopupFrame
    assert(editor:IsVisible())
    editor.BorderBox.IconSelectorEditBox:SetText(name); tick()
    editor.BorderBox.OkayButton:Click(); tick()
    return assert(C_EquipmentSet.GetEquipmentSetID(name))
end
local function findRow(pane, id)
    for _, row in ipairs({pane.ScrollBox.ScrollTarget:GetChildren()}) do
        if row:IsVisible() and row.setID == id then return row end
    end
    error('missing saved row '..id)
end
local function missingLine(row, label)
    GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(row)
    row:GetScript('OnEnter')(row); tick()
    local data = assert(GameTooltip:GetPrimaryTooltipData())
    for _, line in ipairs(data.lines) do
        if line.leftText == ITEM_MISSING:format(label) then return true end
    end
    return false
end
local function checkRow(row, id, lost, bags)
    local _, _, _, equipped, items, actualEquipped, actualBags, actualLost = C_EquipmentSet.GetEquipmentSetInfo(id)
    assert(equipped==(lost==0 and bags==0), "isEquipped")
    assert(actualEquipped==items-lost-bags, "equipped saved copies")
    local color = lost > 0 and RED_FONT_COLOR or NORMAL_FONT_COLOR
    local r, g, b = row.text:GetTextColor()
    assert(actualLost == lost and actualBags == bags, ('lost=%s bags=%s, expected %s/%s'):format(actualLost,actualBags,lost,bags))
    assert(math.abs(r-color.r)<.001 and math.abs(g-color.g)<.001 and math.abs(b-color.b)<.001, 'saved row color')
end
function verifyEquipment(tooltip)
    A_Admin.ClearBags()
    ToggleCharacter('PaperDollFrame'); tick()
    PaperDollSidebarTab2:Click(); tick()
    local pane = PaperDollFrame.EquipmentManagerPane
    for _, case in ipairs({{16,1728,MAINHANDSLOT},{17,1204,SECONDARYHANDSLOT}}) do
        local slot, item, label = unpack(case)
        A_Admin.EquipItem(slot,item); tick()
        local id = newSet(pane,'Audit '..slot)
        local function check(lost,bags)
            PaperDollEquipmentManagerPane_Update(true); tick()
            local row=findRow(pane,id)
            if tooltip then
                assert(missingLine(row,label)==(lost>0), 'wrong missing slot '..label)
            else
                checkRow(row,id,lost,bags)
            end
        end
        check(0,0)
        PickupInventoryItem(slot); PutItemInBackpack(); tick()
        assert(not GetInventoryItemID('player',slot))
        check(0,1)
        A_Admin.ClearBags(); tick()
        check(1,0)
        A_Admin.AddBagItem(0,1,item,1); tick()
        check(1,0)
        A_Admin.ClearBags()
    end
end
