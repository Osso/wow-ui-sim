for _, name in ipairs({'Audit First Build', 'Audit Separate Build'}) do
    local id = create(name)
    local d = edit(name)
    assert(d.DeleteButton:IsEnabled())
    d.DeleteButton:Click()
    local p = assert(StaticPopup_FindVisible('LOADOUT_CONFIRM_DELETE_DIALOG'))
    p:GetButton1():Click()
    A_Admin.AdvanceTime(.3)
    assert(not p:IsVisible())
    for _, remaining in ipairs(C_ClassTalents.GetConfigIDsBySpecID(PlayerUtil.GetCurrentSpecID())) do
        assert(remaining ~= id)
    end
end
