ToggleCollectionsJournal(2); tick()
for _,pet in ipairs({{'Mechanical Squirrel','BattlePet-0-00000001'},{'Phoenix Hatchling','BattlePet-0-00000002'}}) do
    local button=assert(PetJournal.ScrollBox:FindFrameByPredicate(function(_,data) return data.petID==pet[2] end))
    button:Click(); tick()
    assert(button:IsVisible() and button.owned)
    send('/summonpet '..pet[1]); assert(C_PetJournal.GetSummonedPetGUID()==pet[2])
end
