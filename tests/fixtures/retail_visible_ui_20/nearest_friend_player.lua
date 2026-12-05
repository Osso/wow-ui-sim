A_Admin.SetPartySize(2)
A_Admin.SetPartyMember(1,'Audit Ally',2,80)
A_Admin.SetPartyMember(2,'Audit Other',1,80)
send('/target party2')
for _, token in ipairs({'party1','party2'}) do
    send('/targetfriendplayer 0')
    assert(UnitGUID('target')==UnitGUID(token))
    assert(TargetFrame:IsVisible() and UnitIsPlayer('target'))
end
