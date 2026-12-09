local rows = {
    {factionID=47, name="Ironforge", standing=540},
    {factionID=72, name="Stormwind", standing=1880},
}
for i, row in ipairs(rows) do
    row.reaction, row.currentReactionThreshold, row.nextReactionThreshold = 4, 0, 3000
    row.currentStanding, row.isWatched = row.standing, i ~= selected
end
A_Admin.SetReputationFactions(rows)
local function settle()
    for _=1,25 do A_Admin.AdvanceTime(.1) end
end
settle()
local bar
for _, c in ipairs(StatusTrackingBarManager.barContainers) do
    local candidate = c.bars[StatusTrackingBarInfo.BarsEnum.Reputation]
    if candidate and candidate:IsVisible() then bar = candidate end
end
assert(bar, "initial reputation bar is not visible")
local function check(row)
    assert(C_Reputation.GetWatchedFactionData().factionID == row.factionID)
    bar:GetScript("OnEnter")(bar)
    local text = bar.OverlayFrame.Text:GetText()
    local expected = ("%s %d / 3000"):format(row.name, row.standing)
    assert(bar:IsVisible() and bar.OverlayFrame.Text:IsVisible() and text == expected and bar.StatusBar:GetValue() == row.standing,
        ("watch %s: expected '%s', got '%s' (%s)"):format(row.name, expected, text, bar.StatusBar:GetValue()))
end
check(rows[3-selected])
ToggleCharacter("ReputationFrame")
assert(ReputationFrame:IsVisible())
local button
ReputationFrame.ScrollBox:ForEachFrame(function(frame)
    local element = frame:GetElementData()
    local data = element and C_Reputation.GetFactionDataByIndex(element.index or element.factionIndex)
    if data and data.factionID == rows[selected].factionID then button = frame end
end)
assert(button and button:IsVisible()); button:Click()
local box = ReputationFrame.ReputationDetailFrame.WatchFactionCheckbox
assert(box:IsVisible() and box:IsEnabled() and not box:GetChecked())
box:Click(); assert(box:GetChecked()); settle()
check(rows[selected])
local updates = 0
local observer = CreateFrame("Frame")
observer:RegisterEvent("UPDATE_FACTION")
observer:SetScript("OnEvent", function() updates = updates + 1 end)
C_Reputation.SetWatchedFactionByID(rows[selected].factionID)
assert(updates == 0, "same watch sent a redundant faction update")
box:Click(); settle()
assert(C_Reputation.GetWatchedFactionData() == nil and not bar:IsVisible(), "clearing watch left the bar up")
