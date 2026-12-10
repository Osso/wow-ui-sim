for _,name in ipairs({'Mechanical Squirrel','Sprite Darter Hatchling'}) do
    local species,id=C_PetJournal.FindPetIDByName(name)
    assert(id and visiblePet(id))
    local _, owned=C_PetJournal.GetNumPets()
    A_Admin.SetPetReleaseAllowed(id,true)
    local function prompt()
        visiblePet(id):Click('RightButton'); tick()
        row(BATTLE_PET_RELEASE):Click(); tick()
        return assert(StaticPopup_FindVisible('BATTLE_PET_RELEASE'))
    end
    prompt():GetButton2():Click(); tick()
    assert(visiblePet(id) and C_PetJournal.GetPetInfoByPetID(id)==species)
    prompt():GetButton1():Click(); tick()
    assert(not visiblePet(id) and C_PetJournal.GetPetInfoByPetID(id)==nil)
    local sp, guid=C_PetJournal.FindPetIDByName(name)
    assert(sp==species and guid==nil)
    assert(select(2,C_PetJournal.GetNumPets())==owned-1)
end
