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
local lines = assert(GameTooltip:GetTooltipData()).lines
assert(lines[2].wrapText == true, 'original enhanced command body is not wrapped: '..title)
local function assertColor(line, color, label)
    local r, g, b = line.leftColor:GetRGB()
    local expectedR, expectedG, expectedB = color:GetRGB()
    local rounding = 1 / 255
    assert(math.abs(r - expectedR) <= rounding and math.abs(g - expectedG) <= rounding
        and math.abs(b - expectedB) <= rounding, label..' color does not match: '..title)
end
assertColor(lines[1], HIGHLIGHT_FONT_COLOR, 'title')
assertColor(lines[2], NORMAL_FONT_COLOR, 'body')
local key, tex, token, active, allowed, enabled, spell, checksRange, inRange = GetPetActionInfo(slot)
assert(key == nameKey and tex == textureKey and token == 1 and active == expectedActive,
    'command identity, numeric token or active flag differs')
assert(not allowed and not enabled and spell == nil and checksRange == false and inRange == false)
