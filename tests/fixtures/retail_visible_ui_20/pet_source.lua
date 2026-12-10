local total=C_PetJournal.GetNumPets()
local _, squirrel=C_PetJournal.FindPetIDByName('Mechanical Squirrel')
for _, action in ipairs({{UNCHECK_ALL,false,0},{CHECK_ALL,true,total}}) do
    openPetMenu(SOURCES); row(action[1]):Click(); tick()
    assert(C_PetJournal.IsPetSourceChecked(1)==action[2] and C_PetJournal.IsPetSourceChecked(2)==action[2])
    assert(C_PetJournal.GetNumPets()==action[3])
    assert((visiblePet(squirrel)~=nil)==action[2])
end

local _, phoenix=C_PetJournal.FindPetIDByName('Sprite Darter Hatchling')
openPetMenu(SOURCES); row(BATTLE_PET_SOURCE_1):Click(); tick()
assert(not C_PetJournal.IsPetSourceChecked(1) and C_PetJournal.IsPetSourceChecked(2))
assert(not visiblePet(squirrel) and visiblePet(phoenix))
openPetMenu(SOURCES); row(BATTLE_PET_SOURCE_1):Click(); tick()
assert(visiblePet(squirrel) and visiblePet(phoenix))
