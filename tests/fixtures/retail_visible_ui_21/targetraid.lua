send('/target party2')
for _,j in ipairs({1,2}) do
    send('/targetraid 0')
    assert(UnitGUID('target')==UnitGUID('party'..j) and TargetFrame:IsVisible())
end
