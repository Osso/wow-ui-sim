ToggleCharacter('ReputationFrame')
assert(ReputationFrame:IsVisible(), 'reputation panel did not open')
local function icon(id)
    local row = assert(ReputationFrame.ScrollBox:FindFrameByPredicate(function(_, data)
        return data.factionID == id
    end), 'missing faction '..id)
    assert(row:IsVisible(), 'hidden faction '..id)
    return row.Content.ParagonIcon
end
local reward = icon(2590)
assert(reward:IsShown() and reward.Check:IsShown() and reward.Glow:IsShown(), 'missing pending reward')
assert(not icon(47):IsShown(), 'reward leaked to another faction')
local rep = C_Reputation
assert(rep.IsMajorFaction(2590) and not rep.IsMajorFaction(47))
assert(rep.IsFactionParagon(2590) and not rep.IsFactionParagon(47))
assert(rep.IsFactionParagonForCurrentPlayer(2590) and not rep.IsFactionParagonForCurrentPlayer(47))
assert(select('#', rep.GetFactionParagonInfo(47)) == 0)
local current, threshold, quest, pending, low, storage = rep.GetFactionParagonInfo(2590)
assert(current == 12500 and threshold == 10000 and quest == 53982 and pending and low == false)
assert(select('#', rep.GetFactionParagonInfo(2590)) == 6 and storage == 3, 'missing storage level')
for _, name in ipairs({'IsFactionParagon','IsFactionParagonForCurrentPlayer','IsMajorFaction','GetFactionParagonInfo'}) do
    local query = assert(rawget(rep, name))
    assert(not pcall(query), name..' accepted missing ID')
    assert(not pcall(query, 'wrong'), name..' accepted invalid ID')
end
