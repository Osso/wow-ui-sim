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
local function checkTooltip(row, label, total, lost, bags)
    GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(row)
    row:GetScript('OnEnter')(row); tick()
    local data = assert(GameTooltip:GetPrimaryTooltipData())
    assert(data.lines[1].rightText==ITEMS_VARIABLE_QUANTITY:format(total), 'title includes lost copies')
    local function has(text)
        for _, line in ipairs(data.lines) do
            if line.leftText==text then return true end
        end
        return false
    end
    local equipped=total-lost-bags
    assert(has(ITEMS_EQUIPPED:format(equipped))==(equipped>0), 'equipped count')
    assert(has(ITEMS_IN_INVENTORY:format(bags))==(bags>0), 'bag count')
    assert(has(ITEM_MISSING:format(label))==(lost>0), 'wrong missing slot '..label)
    assert(#data.lines==1+(equipped>0 and 1 or 0)+(bags>0 and 1 or 0)+lost, 'no empty-slot rows')
end
local function checkColor(row, color)
    local r, g, b = row.text:GetTextColor()
    assert(math.abs(r-color.r)<.001 and math.abs(g-color.g)<.001 and math.abs(b-color.b)<.001, 'saved row color')
end
local function checkRow(row, id, total, lost, bags)
    local _, _, _, equipped, items, actualEquipped, actualBags, actualLost = C_EquipmentSet.GetEquipmentSetInfo(id)
    assert(equipped==(lost==0 and bags==0), "isEquipped")
    assert(items==total and actualEquipped==total-lost-bags, "equipped saved copies")
    local color = lost > 0 and RED_FONT_COLOR or NORMAL_FONT_COLOR
    assert(actualLost == lost and actualBags == bags, ('lost=%s bags=%s, expected %s/%s'):format(actualLost,actualBags,lost,bags))
    checkColor(row,color)
end
function verifyEquipment(tooltip)
    A_Admin.ClearBags()
    ToggleCharacter('PaperDollFrame'); tick()
    PaperDollSidebarTab2:Click(); tick()
    local pane = PaperDollFrame.EquipmentManagerPane
    for _, case in ipairs({{16,19168,MAINHANDSLOT},{17,1204,SECONDARYHANDSLOT}}) do
        local slot, item, label = unpack(case)
        A_Admin.EquipItem(slot,item); tick()
        local id = newSet(pane,'Audit '..slot)
        local total=0
        for _, savedID in pairs(C_EquipmentSet.GetItemIDs(id)) do
            if savedID~=0 then total=total+1 end
        end
        local function check(lost,bags,alreadyRefreshed)
            if not alreadyRefreshed then PaperDollEquipmentManagerPane_Update(true); tick() end
            local row=findRow(pane,id)
            if tooltip then
                checkTooltip(row,label,total,lost,bags)
            else
                checkRow(row,id,total,lost,bags)
            end
        end
        check(0,0)
        assert(C_EquipmentSet.UseEquipmentSet(id)); tick(); check(0,0)
        PickupInventoryItem(slot); PutItemInBackpack(); tick()
        assert(not GetInventoryItemID('player',slot))
        check(0,1)
        A_Admin.ClearBags()
        if not tooltip then
            -- These are supplied events, not claims about the native emission order.
            checkColor(findRow(pane,id),NORMAL_FONT_COLOR)
            if slot==16 then A_Admin.FireEvent('BAG_UPDATE',0)
            else A_Admin.FireEvent('PLAYER_EQUIPMENT_CHANGED',slot,false) end
            checkColor(findRow(pane,id),NORMAL_FONT_COLOR)
            tick(); check(1,0,true)
        else
            tick(); check(1,0)
        end
        A_Admin.AddBagItem(0,1,item,1); tick()
        check(1,0)
        A_Admin.ClearBags()
    end
end
