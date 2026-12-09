A_Admin.SetPlayerLevel(80)
A_Admin.ClearBags()
A_Admin.CollectHeirloom(item)
A_Admin.UncollectHeirloom(uncollected)
ToggleCollectionsJournal(4)
tick()
assert(HeirloomsJournal:IsVisible() and C_Heirloom.PlayerHasHeirloom(item))
local function find_button(id)
    local button = EnumerateFrames()
    while button do
        if button:IsVisible() and button:IsObjectType('Button') and button.itemID == id
            and button:GetScript('OnClick') then return button end
        button = EnumerateFrames(button)
    end
end
local row = assert(find_button(item), 'visible heirloom button')
assert(row:IsEnabled())
for slot = 1, C_Container.GetContainerNumSlots(0) do A_Admin.AddBagItem(0, slot, 2840, 1) end
assert(C_Container.GetContainerNumFreeSlots(0) == 0 and C_Container.GetContainerNumFreeSlots(1) > 0)
OpenAllBags()
tick()
assert(not C_Heirloom.PlayerHasHeirloom(uncollected))
C_Heirloom.CreateHeirloom(uncollected)
assert(C_Item.GetItemCount(uncollected) == 0)
row:Click('LeftButton')
tick()
assert(C_Container.GetContainerItemID(1, 1) == item and C_Item.GetItemCount(item) == 1,
    'heirloom did not reach the free carried bag: '..item)
