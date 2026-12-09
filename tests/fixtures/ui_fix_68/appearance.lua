local sources = {
    {id = 990002, category = Enum.TransmogCollectionType.Head, item = 211993},
    {id = 990015, category = Enum.TransmogCollectionType.OneHSword, item = 1728},
}
for _, source in ipairs(sources) do
    A_Admin.AddTransmogAppearance(source.id, source.category, source.item)
    local info = assert(C_TransmogCollection.GetAppearanceSourceInfo(source.id))
    assert(info.category == source.category and info.isCollected, 'numeric source lookup failed')
end
local start, target = sources[from], sources[to]
TransmogUtil.OpenCollectionToItem(start.id)
tick()
local wardrobe = assert(WardrobeCollectionFrame.ItemsCollectionFrame)
assert(wardrobe:IsVisible() and wardrobe:GetActiveCategory() == start.category, 'wrong starting category')
local name = assert(C_Item.GetItemNameByID(target.item))
local link = LinkUtil.FormatLink(LinkTypes.TransmogAppearance, '[' .. name .. ']', target.id)
click_chat_link(link)
assert(wardrobe:IsVisible() and wardrobe:GetActiveCategory() == target.category, 'wrong linked category')
