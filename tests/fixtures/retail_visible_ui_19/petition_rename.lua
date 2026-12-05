A_Admin.OpenPetition('guild','Audit Original','Join us',4,9,UnitName('player'),true,false,{'First Signer'},'Item-0-00000001'); tick()
for _,name in ipairs({'Audit Renamed','Audit Renamed Again'}) do
    local button=PetitionFrameRenameButton
    assert(button:IsVisible() and button:IsEnabled()); button:Click(); tick()
    local dlg=assert(StaticPopup_FindVisible('RENAME_GUILD'))
    dlg:GetEditBox():SetText(name); assert(dlg:GetButton1():IsEnabled())
    dlg:GetButton1():Click(); tick()
    assert(not dlg:IsVisible() and PetitionFrameCharterName:GetText()==name)
    assert(select(2,GetPetitionInfo())==name and GetNumPetitionNames()==1)
end

local oldTitle=select(2,GetPetitionInfo())
assert(select('#',RenamePetition(' '))==0 and select(2,GetPetitionInfo())==oldTitle)
