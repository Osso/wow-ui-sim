local total=C_PetJournal.GetNumPets()
local _, squirrel=C_PetJournal.FindPetIDByName('Mechanical Squirrel')
for _, action in ipairs({{UNCHECK_ALL,false,0},{CHECK_ALL,true,total}}) do
    openPetMenu(SOURCES); row(action[1]):Click(); tick()
    assert(C_PetJournal.IsPetSourceChecked(1)==action[2] and C_PetJournal.IsPetSourceChecked(2)==action[2])
    assert(C_PetJournal.GetNumPets()==action[3])
    assert((visiblePet(squirrel)~=nil)==action[2])
end
