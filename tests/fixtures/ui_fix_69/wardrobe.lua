TransmogUtil.OpenCollectionToSet(previous); tick()
local sets = WardrobeCollectionFrame.SetsCollectionFrame
local function expect_selection(setID, baseID, classID, title)
    assert(WardrobeCollectionFrame:IsVisible() and sets:IsVisible() and sets.DetailsFrame:IsVisible())
    assert(tonumber(sets:GetSelectedSetID()) == setID and sets.DetailsFrame.Name:GetText() == title,
        'ordinary set link did not change the displayed set')
    assert(C_TransmogSets.GetTransmogSetsClassFilter() == classID, 'wrong class filter')
    local row = sets.ListContainer.ScrollBox:FindFrameByPredicate(function(_, data)
        return data.setID == baseID
    end)
    assert(row and row:IsVisible() and row.SelectedTexture:IsShown(), 'wrong selected base row')
end
assert(sets:IsVisible() and sets:GetSelectedSetID() == previous)
assert(sets.DetailsFrame.Name:GetText() ~= expected)
local link = nativeLink or LinkUtil.FormatLink(LinkTypes.TransmogSet, '[' .. expected .. ']', target)
click_chat_link(link)
expect_selection(target, base, class, expected)
if expectedDifficulty then
    local picker = sets.DetailsFrame.VariantSetsDropdown
    assert(picker:IsVisible() and picker:GetText() == expectedDifficulty, 'wrong variant caption')
end
TransmogUtil.OpenCollectionToSet(previous); tick()
TransmogUtil.OpenCollectionToSet(target); tick()
expect_selection(target, base, class, expected)
assert(sets:GetSelectedSetID() == target, 'numeric navigation no longer returns the numeric selector')
if target ~= base then
    TransmogUtil.OpenCollectionToSet(previous); tick()
    local baseTitle = C_TransmogSets.GetSetInfo(base).name
    click_chat_link(LinkUtil.FormatLink(LinkTypes.TransmogSet, '[' .. baseTitle .. ']', base))
    expect_selection(base, base, class, baseTitle)
end
