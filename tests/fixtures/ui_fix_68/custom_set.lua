local catalog = {
    {Enum.TransmogCollectionType.Head, 211993},
    {Enum.TransmogCollectionType.Shoulder, 211995},
    {Enum.TransmogCollectionType.OneHSword, 1728},
}
local items = {}
for i, id in ipairs(ids) do
    local row = catalog[i]
    A_Admin.AddTransmogAppearance(id, row[1], row[2])
    assert(C_TransmogCollection.GetAppearanceSourceInfo(id).isCollected)
    items[i] = ItemUtil.CreateItemTransmogInfo(id, 0, 0)
end
local link = assert(C_TransmogCollection.GetCustomSetHyperlinkFromItemTransmogInfoList(items))
local decoded = assert(C_TransmogCollection.GetItemTransmogInfoListFromCustomSetHyperlink(link))
assert(#decoded == #ids, 'wrong custom-set size')
for i, id in ipairs(ids) do
    local item = decoded[i]
    assert(item.appearanceID == id and item.secondaryAppearanceID == 0 and item.illusionID == 0,
        'wrong custom-set slot at ' .. i)
end
assert(not DressUpFrame:IsVisible(), 'Dressing Room is already open')
click_chat_link(link)
assert(DressUpFrame:IsVisible(), 'the custom-set link did not open Dressing Room')
assert(not CollectionsJournal or not CollectionsJournal:IsVisible(), 'the custom-set link opened Collections')
