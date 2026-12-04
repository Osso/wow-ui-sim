submit('/startattack ' .. requestedUnit)
assert(UnitCastingInfo('player') == 'Auto Attack', 'auto-attack marker missing')
assert(UnitIsUnit('target', 'player'), 'StartAttack replaced the selected unit')
