for _,pet in ipairs(pets) do
    selectPet(pet[3]); assert(PetJournal.SummonButton:GetText()==BATTLE_PET_SUMMON)
    send('/summonpet '..pet[2]); summoned(pet[3])
end
