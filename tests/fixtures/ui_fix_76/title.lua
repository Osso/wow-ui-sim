SetCurrentTitle(-1)
ToggleCharacter('PaperDollFrame'); tick(); PaperDollFrame_SetSidebar(PaperDollFrame, 2); tick()
local pane = PaperDollFrame.TitleManagerPane
assert(pane:IsVisible())
local function caption() return CharacterFrame.TitleContainer.TitleText:GetText() end
local function click(id)
    local row = assert(pane.ScrollBox:FindFrameByPredicate(function(f) return f.titleId == id end))
    assert(row:IsVisible()); row:Click(); tick()
end
local name = UnitName('player')
assert(caption() == name)
local id
for i = 1, GetNumTitles() do
    if GetTitleName(i) == label and IsTitleKnown(i) then id = i; break end
end
assert(id, 'missing title '..label)
click(id)
assert(GetCurrentTitle() == id and pane.selected == id and UnitName('player') == name)
local expected = format(titleFormat, name)
assert(caption() == expected, 'caption: '..caption()..' expected: '..expected)
assert(id == mask, 'incorrect title mask '..id)
click(-1)
assert(GetCurrentTitle() == -1 and caption() == name and UnitName('player') == name)
