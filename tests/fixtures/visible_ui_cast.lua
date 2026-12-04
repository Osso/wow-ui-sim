TargetUnit('player')
A_Admin.SetPlayerHealth(350, 650)
for _, name in ipairs({'Flash of Light', '19750'}) do
    submit('/cast ' .. name)
    assert(UnitCastingInfo('player') == 'Flash of Light')
    assert(C_Spell.IsCurrentSpell(19750))
    assert(C_Spell.GetSpellCooldown(19750).startTime > 0)
    A_Admin.AdvanceTime(3)
    assert(not UnitCastingInfo('player'))
end
submit('/cast No Such Audit Spell')
assert(not UnitCastingInfo('player'))
