ToggleTalentFrame()
assert(PlayerTalentFrame:IsShown(), "talent window is hidden")

for index = 1, 3 do
    local button = _G["PlayerTalentFrameTalent" .. index]
    local expected = talent_name(PanelTemplates_GetSelectedTab(PlayerTalentFrame), button:GetID())
    button:GetScript("OnEnter")(button)
    local name = GameTooltipTextLeft1:GetText()
    assert(name == expected, "name=" .. tostring(name) .. " expected " .. tostring(expected))
    assert(GameTooltip:NumLines() >= 3, "lines=" .. GameTooltip:NumLines())
    GameTooltip:Hide()
end
