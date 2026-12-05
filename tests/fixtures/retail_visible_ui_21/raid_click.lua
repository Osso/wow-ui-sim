send('/target party2')
for _,j in ipairs({2,3}) do
    local member=_G['CompactRaidGroup1Member'..j]
    assert(member:IsVisible() and member:IsEnabled() and member:GetAttribute('unit')=='raid'..j)
    member:Click('LeftButton'); tick()
    assert(UnitGUID('target')==UnitGUID('raid'..j) and TargetFrame:IsVisible())
end
