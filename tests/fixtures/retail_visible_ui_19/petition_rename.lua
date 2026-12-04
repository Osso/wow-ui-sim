A_Admin.OpenPetition('guild','Audit Original','Join us',4,9,UnitName('player'),true,false,{'First Signer'}); tick()
for _,name in ipairs({'Audit Renamed','Audit Renamed Again'}) do
    local button=PetitionFrameRenameButton
    assert(button:IsVisible() and button:IsEnabled()); button:Click(); tick()
    local dlg=assert(StaticPopup_FindVisible('RENAME_GUILD'))
    dlg:GetEditBox():SetText(name); assert(dlg:GetButton1():IsEnabled())
    dlg:GetButton1():Click(); tick()
    assert(not dlg:IsVisible() and PetitionFrameCharterName:GetText()==name)
    assert(select(2,GetPetitionInfo())==name and GetNumPetitionNames()==1)
end
