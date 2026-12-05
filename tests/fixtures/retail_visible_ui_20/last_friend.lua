A_Admin.SetPartySize(2)
A_Admin.SetPartyMember(1,'Audit Ally',2,80)
A_Admin.SetPartyMember(2,'Audit Other',1,80)
for _, token in ipairs({'party1','party2'}) do
    send('/target '..token)
    assert(UnitGUID('target')==UnitGUID(token))
    send('/target enemy1')
    assert(UnitCanAttack('player','target'))
    send('/targetlastfriend 1')
    assert(UnitGUID('target')==UnitGUID(token))
    assert(TargetFrame:IsVisible())
end
