A_Admin.SetPartySize(2)
A_Admin.SetPartyMember(1,'Audit Raider One',1,80)
A_Admin.SetPartyMember(2,'Audit Raider Two',8,80)
A_Admin.SetPartyPolicyFlags(true,true,false,false)
C_PartyInfo.ConvertToRaid(); tick()
assert(IsInRaid() and UnitGUID('party1')~=UnitGUID('party2'))
send('/target party2')
assert(UnitGUID('target')==UnitGUID('party2'))
for _,i in ipairs({1,2}) do
    send('/targetraid 0')
    assert(UnitGUID('target')==UnitGUID('party'..i) and TargetFrame:IsVisible())
end
