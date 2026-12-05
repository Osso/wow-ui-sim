A_Admin.SetPlayerClass(3); A_Admin.LearnSpell(883); A_Admin.LearnSpell(83242)
A_Admin.SetAvailablePetSpecInfos({{specIndex=1,specID=74,specializationName='Ferocity'},{specIndex=2,specID=79,specializationName='Cunning'},{specIndex=3,specID=81,specializationName='Tenacity'}})
local function pet(slot,name) return {slotID=slot,icon=132203+slot,name=name,level=60+slot,familyName='Cat',specialization='Ferocity',type='Beast',petAbilities={17253},specAbilities={264667},displayID=1000+slot,isFavorite=false,isExotic=false,uiModelSceneID=900+slot,petNumber=700+slot,creatureID=800+slot,specID=74} end
local a=pet(1,'Audit Active'); A_Admin.SetActivePetList({a}); A_Admin.SetStablePetInfo(1,a)
A_Admin.SetStablePetInfo(7,pet(7,'Audit Stabled')); A_Admin.SetStablePetInfo(8,pet(8,'Audit Second'))
A_Admin.SetStablePetInfo(Constants.PetConsts_PostCata.EXTRA_PET_STABLE_SLOT+1,nil)
A_Admin.FireEvent('PET_STABLE_SHOW'); tick()
for _,slot in ipairs({7,8}) do
    local r=assert(findFrame(function(b) return b.petData and b.petData.slotID==slot and b:IsObjectType('Button') and b:GetScript('OnDragStart') end))
    assert(r:IsEnabled() and not GetCursorInfo()); r:GetScript('OnDragStart')(r); tick()
    local kind,id=GetCursorInfo(); assert(kind=='pet' and id==slot)
    assert(C_StableInfo.GetStablePetInfo(slot).name==r.petData.name)
    ClearCursor(); assert(not GetCursorInfo())
end
