ToggleTalentFrame()
assert(PlayerTalentFrame:IsShown(), "talent window is hidden")

for index = 1, 3 do
    local button = _G["PlayerTalentFrameTalent" .. index]
    local talent = C_SpecializationInfo.GetTalentInfo({
        specializationIndex = PanelTemplates_GetSelectedTab(PlayerTalentFrame),
        talentIndex = button:GetID(),
    })
    button:GetScript("OnEnter")(button)
    local name = GameTooltipTextLeft1:GetText()
    assert(name == talent.name, "name=" .. tostring(name) .. " expected " .. tostring(talent.name))
    assert(GameTooltip:NumLines() >= 3, "lines=" .. GameTooltip:NumLines())
    GameTooltip:Hide()
end
