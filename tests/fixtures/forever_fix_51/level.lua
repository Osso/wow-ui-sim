ToggleCharacter('PaperDollFrame')
A_Admin.AdvanceTime(.6)
local function check(expected, phase)
    assert(CharacterFrame:IsVisible() and CharacterLevelText:IsVisible() and PlayerLevelText:IsVisible())
    assert(UnitLevel('player') == expected and UnitEffectiveLevel('player') == expected)
    local portrait, panel = PlayerLevelText:GetText(), CharacterLevelText:GetText()
    assert(tonumber(portrait) == expected and panel:find('Level '..expected..' ', 1, true),
        ('%s: expected level %d; portrait=%s; panel=%s'):format(phase, expected, portrait, panel))
end
check(before, 'initial labels')
A_Admin.SetPlayerLevel(after)
A_Admin.AdvanceTime(1.2)
check(after, 'labels after host level transition')
