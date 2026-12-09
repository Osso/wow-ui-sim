local sources = {
    {id = 990002, category = Enum.TransmogCollectionType.Head, item = 211993},
    {id = 990015, category = Enum.TransmogCollectionType.OneHSword, item = 1728},
    -- R88h242 verified the two source/item pairs below in the 70688 base rows.
    {id = 19, category = Enum.TransmogCollectionType.Shirt, item = 38, name = "Recruit's Shirt"},
    {id = 15, category = Enum.TransmogCollectionType.OneHSword, item = 25, name = 'Worn Shortsword'},
}
local start, target = sources[from], sources[to]
for _, source in ipairs({start, target}) do
    A_Admin.AddTransmogAppearance(source.id, source.category, source.item)
    local info = assert(C_TransmogCollection.GetAppearanceSourceInfo(source.id))
    assert(info.category == source.category and info.isCollected, 'numeric source lookup failed')
    assert(tonumber(info.itemLink:match('item:(%d+)')) == source.item, 'wrong linked item')
end
TransmogUtil.OpenCollectionToItem(start.id)
tick()
local wardrobe = assert(WardrobeCollectionFrame.ItemsCollectionFrame)
assert(wardrobe:IsVisible() and wardrobe:GetActiveCategory() == start.category, 'wrong starting category')
local name = target.name or assert(C_Item.GetItemNameByID(target.item))
local link = LinkUtil.FormatLink(LinkTypes.TransmogAppearance, '[' .. name .. ']', target.id)
click_chat_link(link)
assert(wardrobe:IsVisible() and wardrobe:GetActiveCategory() == target.category, 'wrong linked category')
