ToggleCollectionsJournal(2); tick()
local function selectPet(guid)
    local row = assert(PetJournal.ScrollBox:FindFrameByPredicate(function(_, data)
        return data.petID == guid
    end))
    assert(row:IsVisible() and row.owned)
    row:Click('LeftButton'); tick()
    assert(PetJournal.SummonButton:IsVisible() and PetJournal.SummonButton:IsEnabled())
    return row
end
local function assertActive(guid, row)
    assert(PetJournal.SummonButton:GetText() == PET_DISMISS and row.dragButton.ActiveTexture:IsVisible(),
        'journal does not show the active companion: '..guid)
    assert(C_PetJournal.GetSummonedPetGUID() == guid)
end
