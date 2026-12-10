ToggleCollectionsJournal(2); tick()
for _,pet in ipairs({{'Mechanical Squirrel','BattlePet-0-00000001'},{'Sprite Darter Hatchling','BattlePet-0-00000002'}}) do
    local button=assert(PetJournal.ScrollBox:FindFrameByPredicate(function(_,data) return data.petID==pet[2] end))
    button:Click(); tick()
    assert(button:IsVisible() and button.owned)
    send('/summonpet '..pet[1]); assert(C_PetJournal.GetSummonedPetGUID()==pet[2])
end

function AuditCheckPetLookup(first, second)
    local function check(expectedID, expectedGUID, ...)
        assert(select('#', ...) == 2)
        local species, guid = ...
        assert(species == expectedID and guid == expectedGUID)
    end
    check(first, 'BattlePet-0-00000001', C_PetJournal.FindPetIDByName('mechanical squirrel'))
    check(first, 'BattlePet-0-00000001', C_PetJournal.FindPetIDByName('AUDIT CUSTOM'))
    check(second, 'BattlePet-0-00000002', C_PetJournal.FindPetIDByName('Sprite Darter Hatchling'))
    assert(select('#', C_PetJournal.FindPetIDByName('Missing Audit Pet')) == 0)
    assert(select('#', C_PetJournal.FindPetIDByName('Mechanical')) == 0)
end
