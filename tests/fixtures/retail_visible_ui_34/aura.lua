A_Admin.SetManualClock(100)
local function hover(frame, spell, name, filter)
    local selected
    for _, b in ipairs(frame.auraFrames) do
        if b:IsVisible() and b.buttonInfo and b.buttonInfo.index then
            local data = C_UnitAuras.GetAuraDataByIndex('player', b.buttonInfo.index, b:GetFilter())
            if data and data.spellId == spell then selected = b; break end
        end
    end
    assert(selected and selected:GetFilter() == filter, 'missing original aura button for '..name)
    A_Admin.SetMouseOverFrame(selected)
    assert(selected:IsMouseOver())
    selected:GetScript('OnEnter')(selected, true)
    assert(GameTooltip:IsVisible() and GameTooltip:NumLines() > 0, 'no HUD tooltip for '..name)
    assert(GameTooltipTextLeft1:GetText() == name, 'wrong HUD tooltip for '..name)
    selected:GetScript('OnLeave')(selected)
end
A_Admin.ClearBuffs()
A_Admin.AddBuff(21562, 'Power Word: Fortitude', 135987, 60, 2, 'player')
A_Admin.AddDebuff(spell, name, icon, 60, 2, 'Magic')
A_Admin.AdvanceTime(.5)
hover(BuffFrame, 21562, 'Power Word: Fortitude', 'HELPFUL')
hover(DebuffFrame, spell, name, 'HARMFUL')
