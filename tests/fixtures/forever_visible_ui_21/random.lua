local function ownership(first,second)
    for i=1,C_PetJournal.GetNumPets() do
        local _,species=C_PetJournal.GetPetInfoByIndex(i)
        if species==first or species==second then A_Admin.CollectPet(species) else A_Admin.UncollectPet(species) end
    end
    A_Admin.FireEvent('PET_JOURNAL_LIST_UPDATE'); tick()
    assert(#C_PetJournal.GetOwnedPetIDs()==(second and 2 or 1), 'ownership fixture')
end
for _,pet in ipairs(pets) do
    ownership(pet[1]); selectPet(pet[3]); assert(not C_PetJournal.HasFavoritePets())
    send('/randomfavoritepet'); assert(not C_PetJournal.GetSummonedPetGUID(), 'empty favorite pool must not summon')
    send('/randompet'); summoned(pet[3]); PetJournal.SummonButton:Click(); tick()
    assert(not C_PetJournal.GetSummonedPetGUID())
end
ownership(pets[1][1],pets[2][1])
for _,pet in ipairs(pets) do
    selectPet(pet[3]); C_PetJournal.SetFavorite(pet[3],1); tick()
    assert(C_PetJournal.HasFavoritePets()); send('/randomfavoritepet'); summoned(pet[3])
    PetJournal.SummonButton:Click(); tick(); C_PetJournal.SetFavorite(pet[3],0); tick()
    assert(not C_PetJournal.GetSummonedPetGUID() and not C_PetJournal.HasFavoritePets())
end
