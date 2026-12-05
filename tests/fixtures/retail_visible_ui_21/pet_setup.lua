ToggleCollectionsJournal(2); tick()
local b=PetJournal.SummonRandomPetSpellFrame.Button
assert(b:IsVisible() and b:IsEnabled())
local pets={}
for _,r in PetJournal.ScrollBox:EnumerateFrames() do
    if r:IsVisible() and r.petID and r.owned and #pets<2 then pets[#pets+1]=r.petID end
end
assert(#pets==2 and pets[1]~=pets[2])
local function selectPet(id)
    for _,r in PetJournal.ScrollBox:EnumerateFrames() do if r:IsVisible() and r.petID==id then r:Click('LeftButton'); tick(); return r end end
    error('missing pet '..id)
end
local function favorite(id,enabled)
    local r=selectPet(id); r:Click('RightButton'); tick(); row(enabled and BATTLE_PET_FAVORITE or BATTLE_PET_UNFAVORITE):Click(); tick()
end
