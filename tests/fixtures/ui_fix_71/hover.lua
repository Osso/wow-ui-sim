local function reset(t)
    t:Hide(); t:ClearHandlerInfo(); t:ClearLines()
end
local function show_tip(button, compare)
    reset(GameTooltip)
    A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button, compare)
    tick()
    assert(GameTooltip:IsVisible(), 'tooltip not visible')
end
local function assert_row(t, row, expected)
    assert(t:IsVisible(), 'tooltip not visible')
    local actual = t:GetLeftLine(row):GetText()
    assert(actual == expected, 'expected '..expected..', got '..tostring(actual))
end
