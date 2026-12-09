local berserker = StanceBar.actionButtons[3]
assert(StanceBar:IsVisible() and not berserker:IsVisible(), 'Berserker Stance must not show at 29')
A_Admin.SetPlayerLevel(30)
A_Admin.AdvanceTime(.6)
assert(berserker:IsVisible() and berserker.icon:GetTexture() == 132275,
    'level transition did not refresh the original Berserker Stance button')
