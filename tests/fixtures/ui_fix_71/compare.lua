ToggleCharacter('PaperDollFrame'); tick(); open_bag()
local bag = find_bag(2)
bag:Click('LeftButton'); assert(select(2, GetCursorInfo()) == item)
local dest = CharacterHeadSlot
assert(dest:IsVisible()); dest:Click('LeftButton'); tick(); ClearCursor()
assert(GetInventoryItemID('player', 1) == item)
assert(C_Item.GetCurrentItemLevel(ItemLocation:CreateFromEquipmentSlot(1)) == upgraded)
if check == 'equipped' then
    show_tip(dest)
    assert_row(GameTooltip, 1, name)
    assert_row(GameTooltip, 2, ITEM_LEVEL:format(upgraded))
else
    HideUIPanel(CharacterFrame); tick()
    A_Admin.ClearBags(); A_Admin.AddBagItem(0, 2, other, 1); tick(); open_bag()
    SetCVar('alwaysCompareItems', 1)
    local candidate = find_bag(2)
    show_tip(candidate, true); candidate:OnUpdate(); tick()
    assert_row(ShoppingTooltip1, 1, name)
    assert_row(ShoppingTooltip1, 2, ITEM_LEVEL:format(upgraded))
end
