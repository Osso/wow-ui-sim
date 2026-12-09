local button = PetActionBar.actionButtons[slot]
assert(button:IsVisible() and button.icon:GetTexture(), 'command icon is not visible')
local function hover(uber)
    SetCVar('UberTooltips', uber)
    button:GetScript('OnEnter')(button, true)
end
hover('0')
local basic = GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText()
assert(type(basic) == 'string' and basic:sub(1, #title) == title and GameTooltip:NumLines() == 1,
    'original simple hover did not show '..title)
button:GetScript('OnLeave')(button)
hover('1')
local rich = GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText()
assert(rich == title, 'original enhanced hover for '..title..': '..tostring(rich))
local details = GameTooltip:NumLines() >= 2 and GameTooltip:GetLeftLine(2):GetText()
assert(details == body, 'original enhanced body for '..title..': '..tostring(details))
local key, tex, token, active, allowed, enabled, spell, checksRange, inRange = GetPetActionInfo(slot)
assert(key == nameKey and tex == textureKey and token == 1 and active == expectedActive,
    'command identity, numeric token or active flag differs')
assert(not allowed and not enabled and spell == nil and checksRange == false and inRange == false)
