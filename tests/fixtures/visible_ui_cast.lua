TargetUnit('player')
A_Admin.SetPlayerHealth(350, 650)
for _, name in ipairs({'Flash of Light', 'Holy Light'}) do
    submit('/cast ' .. name)
    assert(UnitCastingInfo('player') == name, 'not casting ' .. name)
    A_Admin.AdvanceTime(4)
    assert(not UnitCastingInfo('player'), 'named cast did not finish')
end
assert(C_Spell.DoesSpellExist('19750') and not C_Spell.DoesSpellExist('2147483647'))
submit('/cast 19750')
assert(not UnitCastingInfo('player'), 'cast by name reinterpreted numeric text as an ID')
submit('/cast No Such Audit Spell')
assert(not UnitCastingInfo('player'), 'unknown name started a cast')
