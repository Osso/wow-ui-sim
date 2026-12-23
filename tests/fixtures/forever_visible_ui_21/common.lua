local function tick() A_Admin.AdvanceTime(.4) end
local pets={{39,'Mechanical Squirrel','BattlePet-0-00000001'}, {87,'Sprite Darter Hatchling','BattlePet-0-00000002'}}
ToggleCollectionsJournal(2); tick()
local function selectPet(id)
    local f=EnumerateFrames()
    while f do
        if f:IsVisible() and f.owned and f.petID==id and f.dragButton and f:GetScript('OnClick') then
            f:Click('LeftButton'); tick(); assert(PetJournal.SummonButton:IsEnabled()); return f
        end
        f=EnumerateFrames(f)
    end
    error('missing visible companion '..id)
end
local function send(text)
    ChatFrameUtil.OpenChat('',ChatFrame1); tick()
    local e=assert(ChatFrameUtil.GetActiveWindow())
    e:SetText(text); e:GetScript('OnEnterPressed')(e); tick()
    assert(e:GetText()=='', 'command did not clear '..text)
end
local function summoned(id)
    assert(C_PetJournal.GetSummonedPetGUID()==id, 'wrong summoned companion '..id)
    assert(PetJournal.SummonButton:GetText()==PET_DISMISS, 'caption did not refresh')
end
