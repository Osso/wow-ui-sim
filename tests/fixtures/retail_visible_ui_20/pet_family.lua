local total=C_PetJournal.GetNumPets()
local _, squirrel=C_PetJournal.FindPetIDByName('Mechanical Squirrel')
for _, action in ipairs({{UNCHECK_ALL,false,0},{CHECK_ALL,true,total}}) do
    openPetMenu(PET_FAMILIES); row(action[1]):Click(); tick()
    assert(C_PetJournal.IsPetTypeChecked(1)==action[2] and C_PetJournal.IsPetTypeChecked(10)==action[2])
    assert(C_PetJournal.GetNumPets()==action[3])
    assert((visiblePet(squirrel)~=nil)==action[2])
end
