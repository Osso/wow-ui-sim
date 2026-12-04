A_Admin.SetEnemyPool({name='Audit Ogre', level=20}, {name='Audit Gnoll', level=22})
TargetUnit('player')
for index, name in ipairs({'Audit Ogre', 'Audit Gnoll'}) do
    submit('/startattack enemy' .. index)
    assert(UnitName('target') == name)
    assert(UnitCastingInfo('player') == 'Auto Attack')
    submit('/stopattack')
    assert(not UnitCastingInfo('player'))
end
submit('/startattack player')
assert(UnitName('target') == 'Audit Gnoll' and not UnitCastingInfo('player'))
