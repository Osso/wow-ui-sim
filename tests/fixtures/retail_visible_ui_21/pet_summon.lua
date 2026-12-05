assert(not C_PetJournal.HasFavoritePets())
for _,id in ipairs(pets) do
    favorite(id,true); assert(C_PetJournal.HasFavoritePets())
    assert(C_PetJournal.GetSummonedPetGUID()~=id and PetJournal.SummonButton:GetText()==BATTLE_PET_SUMMON)
    b:Click(); tick(); assert(C_PetJournal.GetSummonedPetGUID()==id and PetJournal.SummonButton:GetText()==PET_DISMISS)
    favorite(id,false); assert(not C_PetJournal.HasFavoritePets())
end
