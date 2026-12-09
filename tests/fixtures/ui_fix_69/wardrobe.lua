A_Admin.SetTransmogSetCatalog({
    {setID=9101, name='Warrior test set', classMask=1, collected=true, validForCharacter=true,
     primaryAppearances={{appearanceID=8101,collected=true}}},
    {setID=9201, name='Paladin test set', classMask=2, collected=true, validForCharacter=true,
     primaryAppearances={{appearanceID=8201,collected=true}}},
    {setID=9202, baseSetID=9201, name='Paladin test variant', description='Heroic', classMask=2,
     collected=true, validForCharacter=true, primaryAppearances={{appearanceID=8202,collected=true}}},
})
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
local link = LinkUtil.FormatLink(LinkTypes.TransmogSet, '[' .. expected .. ']', target)
click_chat_link(link)
expect_selection(target, base, class, expected)
TransmogUtil.OpenCollectionToSet(previous); tick()
TransmogUtil.OpenCollectionToSet(target); tick()
expect_selection(target, base, class, expected)
assert(sets:GetSelectedSetID() == target, 'numeric navigation no longer returns the numeric selector')
