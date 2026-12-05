for _,signers in ipairs({{'First Signer'},{'First Signer','Second Signer'}}) do
    A_Admin.OpenPetition('guild','Audit Charter','Join us',4,9,'Audit Leader',false,true,signers); tick()
    local button=PetitionFrameSignButton
    assert(button:IsVisible() and button:IsEnabled() and CanSignPetition())
    button:Click('LeftButton'); tick()
    local popup=StaticPopup_FindVisible('CONFIRM_GUILD_CHARTER_SIGNATURE')
    if popup then popup:GetButton1():Click(); tick() end
    assert(GetNumPetitionNames()==#signers+1 and not CanSignPetition())
    assert(not button:IsEnabled())
    assert(_G['PetitionFrameMemberName'..(#signers+1)]:GetText()==UnitName('player'))
    HideUIPanel(PetitionFrame)
end
