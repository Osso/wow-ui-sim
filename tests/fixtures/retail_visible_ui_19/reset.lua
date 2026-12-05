A_Admin.SetGlobalObservations('{"showResetInstances":true}')
for _,confirm in ipairs({false,true}) do
    PlayerFrame:Click('RightButton'); tick()
    row(RESET_INSTANCES):Click(); tick()
    local dlg=assert(StaticPopup_FindVisible('CONFIRM_RESET_INSTANCES'))
    local button=confirm and dlg:GetButton1() or dlg:GetButton2()
    assert(button:IsEnabled()); button:Click(); tick()
    assert(not dlg:IsVisible())
end
