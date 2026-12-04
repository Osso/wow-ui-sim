A_Admin.SetPlayerClass(3)
A_Admin.LearnSpell(883)
A_Admin.LearnSpell(83242)
A_Admin.SetManualClock(100)
local function tick() A_Admin.AdvanceTime(.4) end
A_Admin.SetAvailablePetSpecInfos({
    {specIndex=1,specID=74,specializationName='Ferocity'},
    {specIndex=2,specID=79,specializationName='Cunning'},
    {specIndex=3,specID=81,specializationName='Tenacity'},
})
local function suppliedPet(slot, name, family)
    return {slotID=slot,icon=132203+slot,name=name,level=60+slot,familyName=family,
        specialization='Ferocity',type='Beast',petAbilities={17253},specAbilities={264667},
        displayID=1000+slot,isFavorite=false,isExotic=false,uiModelSceneID=900+slot,
        petNumber=700+slot,creatureID=800+slot,specID=74}
end
local a = suppliedPet(1, 'Audit Cat', 'Cat')
local b = suppliedPet(2, 'Audit Wolf', 'Wolf')
A_Admin.SetActivePetList({a,b})
A_Admin.SetStablePetInfo(1,a)
A_Admin.SetStablePetInfo(2,b)
A_Admin.SetStablePetInfo(Constants.PetConsts_PostCata.EXTRA_PET_STABLE_SLOT+1,nil)
A_Admin.FireEvent('PET_STABLE_SHOW')
tick()
local panel = StableFrame
local info = panel.PetModelScene.PetInfo
local function selectPet(slot)
    assert(panel:IsVisible())
    for _, button in ipairs(panel.ActivePetList.PetButtons) do
        if button.petData and button.petData.slotID == slot then
            assert(button:IsVisible() and button:IsEnabled())
            button:Click('LeftButton')
            tick()
            assert(info:IsVisible() and info.petData.slotID == slot)
            return
        end
    end
    error('Original stable button missing for ' .. slot)
end
