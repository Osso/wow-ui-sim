A_Admin.SetPartySize(2)
A_Admin.SetPartyMember(1, "Audit Thrynn", 1, 40)
A_Admin.SetPartyMember(2, "Audit Brakka", 1, 40)
A_Admin.SetPartyMemberHealth(1, 45, 100)
A_Admin.SetPartyMemberHealth(2, 73, 100)
local frames = {}
for f in PartyFrame.PartyMemberFramePool:EnumerateActive() do frames[f:GetUnit()] = f end
local function sample(index, connected, health)
    local unit = "party" .. index
    local frame = frames[unit]
    assert(frame and frame:IsVisible() and UnitIsConnected(unit) == connected)
    assert(frame.HealthBarContainer.HealthBar:GetValue() == health)
    return frame.PartyMemberOverlay.Disconnect:IsVisible() == not connected
        and frame.Portrait:IsDesaturated() == not connected
end
local health = {45, 73}
local peer = 3 - member
assert(sample(member, true, health[member]) and sample(peer, true, health[peer]))
A_Admin.SetPartyMemberConnected(member, false)
assert(sample(peer, true, health[peer]))
local disconnected = sample(member, false, 100)
A_Admin.SetPartyMemberConnected(member, true)
assert(sample(peer, true, health[peer]))
assert(disconnected and sample(member, true, health[member]),
    ("party%d: original portrait did not follow disconnect and reconnect"):format(member))
