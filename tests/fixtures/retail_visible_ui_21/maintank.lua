for j=1,2 do
    local u='party'..j
    assert(not GetPartyAssignment('MAINTANK',u))
    send('/maintank '..u)
    assert(GetPartyAssignment('MAINTANK',u) and GetPartyAssignment('MAINTANK','raid'..(j+1)))
end
