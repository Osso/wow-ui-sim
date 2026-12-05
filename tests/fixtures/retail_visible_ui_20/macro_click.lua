assert(not CharacterFrame:IsVisible())
for _, button in ipairs({'CharacterMicroButton','PlayerSpellsMicroButton'}) do
    local b=_G[button]
    assert(b:IsVisible() and b:IsEnabled() and not b:HasAccessConstraints())
    send('/click '..button)
    if button=='CharacterMicroButton' then
        assert(CharacterFrame:IsVisible())
        send('/click '..button)
        assert(not CharacterFrame:IsVisible())
    else
        assert(PlayerSpellsFrame:IsVisible())
        send('/click '..button)
        assert(not PlayerSpellsFrame:IsVisible())
    end
end
