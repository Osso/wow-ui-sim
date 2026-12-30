local name = assert(C_Item.GetItemNameByID(item))
assert(PlayerHasToy(item))
ToggleCollectionsJournal(3)
ToyBox.searchBox:SetText(name)
tick()
assert(ToyBox:IsVisible())
local button = find(function(f)
    return f.itemID == item and f:GetParent() == ToyBox.iconsFrame
end)

local function hoverLines()
    GameTooltip:Hide()
    GameTooltip:ClearHandlerInfo()
    GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button, true)
    assert(GameTooltip:IsVisible() and GameTooltipTextLeft1:GetText() == name)
    local lines = {}
    for i = 1, GameTooltip:NumLines() do
        lines[i] = GameTooltip:GetLeftLine(i):GetText()
    end
    return lines
end

local baseline = hoverLines()
A_Admin.SetItemCooldown(item, seconds)
A_Admin.AdvanceTime(2)
local active = hoverLines()
local expected = ITEM_COOLDOWN_TIME:format(SECONDS_ABBR:format(seconds - 2)):gsub('|4(.-):(.-);', '%2')
assert(#active == #baseline + 1 and active[#active] == expected, name..' live cooldown')
A_Admin.AdvanceTime(seconds)
local expired = hoverLines()
assert(#expired == #baseline, name..' expired row: '..table.concat(expired, ' / '))
for i, line in ipairs(baseline) do
    assert(expired[i] == line, name..' expired cooldown changed another line')
end
