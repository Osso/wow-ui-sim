local function header(name)
    return {factionID=0, name=name, reaction=4, currentReactionThreshold=0, nextReactionThreshold=0, currentStanding=0, isHeader=true}
end
local function faction(id, name, standing, inactive)
    return {factionID=id, reputationIndex=id, name=name, description=name, reaction=5,
        currentReactionThreshold=3000, nextReactionThreshold=9000, currentStanding=standing,
        isChild=true, canSetInactive=true, isInactive=inactive}
end
A_Admin.SetReputationFactions({header('Alliance'), faction(72, 'Stormwind', 4500),
    faction(47, 'Ironforge', 3250), header('Inactive'), faction(69, 'Darnassus', 4200, true)})
A_Admin.SetManualClock(100)
local panel = assert(ReputationFrame)
CharacterFrame.activeSubframe = 'ReputationFrame'
ShowUIPanel(CharacterFrame)
panel:Show()
local function tick()
    for i=1,5 do A_Admin.AdvanceTime(.4) end
end
tick()
assert(panel:IsVisible())
local function row(name)
    return panel.ScrollBox:FindFrameByPredicate(function(_, data) return data.name == name end)
end
local function visible(name)
    local frame = row(name)
    assert(frame and frame:IsVisible(), name .. ' not visible')
    return frame
end
local function index(name)
    for i=1,C_Reputation.GetNumFactions() do
        if C_Reputation.GetFactionDataByIndex(i).name == name then return i end
    end
end
local function check_order(names)
    assert(C_Reputation.GetNumFactions() == #names, 'wrong public row count')
    assert(panel.ScrollBox:GetDataProvider():GetSize() == #names, 'wrong displayed row count')
    local previous
    for i, name in ipairs(names) do
        assert(index(name) == i, 'wrong public order for ' .. name)
        local frame = visible(name)
        local _, y = frame:GetRect()
        assert(y and (not previous or y < previous), 'wrong displayed order for ' .. name)
        previous = y
    end
end
local initial = {'Alliance','Stormwind','Ironforge','Inactive','Darnassus'}
check_order(initial)
