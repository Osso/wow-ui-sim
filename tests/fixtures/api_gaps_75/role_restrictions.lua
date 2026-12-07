local cases = {
    {LFDRoleCheckPopupRoleButtonTank, INSTANCE_UNAVAILABLE_SELF_LEVEL_TOO_LOW},
    {LFDRoleCheckPopupRoleButtonHealer, INSTANCE_UNAVAILABLE_SELF_RAID_LOCKED},
}
for _, case in ipairs(cases) do
    local button, expected = unpack(case)
    assert(expected and not button.permDisabled)
    GameTooltip:Hide()
    button:Disable()
    button:GetScript('OnEnter')(button)
    assert(GameTooltip:IsShown())
    assert(GameTooltip:GetLeftLine(2):GetText() == expected)
end
