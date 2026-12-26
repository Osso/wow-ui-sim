A_Admin.ClearBags()
for slot = 1, 19 do A_Admin.UnequipItem(slot) end
A_Admin.EquipItem(slot, worn)
A_Admin.SetEquippedItemDurability(slot, 0, wearMax)
A_Admin.AddBagItem(0, 1, fresh, 1)
A_Admin.SetBagItemDurability(0, 1, freshMax, freshMax)
ToggleCharacter('PaperDollFrame')
open_bag()
assert(_G[button]:IsVisible() and DurabilityFrame:IsVisible())
find_bag(1):Click('LeftButton')
assert(select(2, GetCursorInfo()) == fresh)
_G[button]:Click('LeftButton')
assert(not GetCursorInfo(), 'the displaced item goes to the source slot, not on the cursor')
tick()
assert(GetInventoryItemID('player', slot) == fresh and C_Container.GetContainerItemID(0, 1) == worn)
if check == 'warning' then
    assert(not DurabilityFrame:IsVisible(), 'broken-item warning did not clear on normal refresh')
elseif check == 'displaced' then
    local current, maximum = C_Container.GetContainerItemDurability(0, 1)
    assert(current == 0 and maximum == wearMax, 'displaced item lost durability')
else
    local current, maximum = GetInventoryItemDurability(slot)
    assert(current == freshMax and maximum == freshMax, 'replacement durability: '..tostring(current)..'/'..tostring(maximum))
end
