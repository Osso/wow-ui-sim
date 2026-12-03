A_Admin.SetReputationFactions({
    {factionID=72,name="Audit Stormwind",reaction=5,currentReactionThreshold=3000,nextReactionThreshold=9000,currentStanding=4500,isWatched=true},
    {factionID=47,canToggleAtWar=true,canSetInactive=true,name="Audit Ironforge",description="Audit mountain description.",reaction=4,currentReactionThreshold=0,nextReactionThreshold=3000,currentStanding=1250},
})
A_Admin.SetManualClock(100)
ToggleCharacter("ReputationFrame")
A_Admin.AdvanceTime(.1)
local row = ReputationFrame.ScrollBox:FindFrameByPredicate(function(_, data) return data.factionID == 47 end)
assert(row)
row:Click("LeftButton")
local checkbox = ReputationFrame.ReputationDetailFrame.AtWarCheckbox
assert(checkbox:IsVisible() and checkbox:IsEnabled())
assert(not checkbox:GetChecked() and not C_Reputation.GetFactionDataByID(47).atWarWith)
for _, expected in ipairs({true, false}) do
    checkbox:Click()
    A_Admin.AdvanceTime(.4)
    assert(checkbox:GetChecked() == expected)
    assert(C_Reputation.GetFactionDataByID(47).atWarWith == expected)
    assert(not C_Reputation.GetFactionDataByID(72).atWarWith)
end
