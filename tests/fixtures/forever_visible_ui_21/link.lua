SetModifiedClick('CHATLINK','SHIFT'); SetModifiedClick('SPLITSTACK','CTRL')
for i,pet in ipairs(pets) do
    local r=selectPet(pet[3]); local b=i==1 and r or r.dragButton
    ChatFrameUtil.OpenChat('',ChatFrame1); tick()
    local e=assert(ChatFrameUtil.GetActiveWindow()); e:SetText('')
    A_Admin.SetShiftKeyDown(true); assert(IsModifiedClick('CHATLINK'))
    b:Click('LeftButton'); A_Admin.SetShiftKeyDown(false); tick()
    local text=e:GetText()
    local kind,options,name=LinkUtil.ExtractLink(text)
    assert(kind=='battlepet', 'chat lacks selected pet link: '..text)
    local species,level,quality,health,power,speed=strsplit(':',options)
    local _,expectedHealth,expectedPower,expectedSpeed,expectedQuality=C_PetJournal.GetPetStats(pet[3])
    assert(tonumber(species)==pet[1] and name=='['..pet[2]..']', 'wrong companion link: '..text)
    assert(tonumber(level)==select(3,C_PetJournal.GetPetInfoByPetID(pet[3])))
    assert(tonumber(quality)==expectedQuality and tonumber(health)==expectedHealth and tonumber(power)==expectedPower and tonumber(speed)==expectedSpeed)
end
