local function tick() A_Admin.AdvanceTime(.4) end
local function hover(button)
    assert(button:IsVisible())
    GameTooltip:Hide(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button, true); tick()
    assert(GameTooltip:IsVisible(), 'missing tooltip for '..title)
    assert(GameTooltip:NumLines() >= 1)
    assert(GameTooltip:GetLeftLine(1):GetText() == title)
    local lines = {}
    for i=1,GameTooltip:NumLines() do
        lines[i] = GameTooltip:GetLeftLine(i):GetText()
    end
    return table.concat(lines, '\n')
end
ToggleCollectionsJournal(3); tick()
local toy
for _, button in ipairs({ToyBox.iconsFrame:GetChildren()}) do
    if button:IsVisible() and button.itemID == id and PlayerHasToy(id) then toy = button; break end
end
assert(toy, 'visible owned toy missing')
local journal = hover(toy)
local dest = ActionButton12
A_Admin.ClearActionSlot(dest.action)
A_Admin.FireEvent('ACTIONBAR_SLOT_CHANGED', dest.action); tick()
assert(dest:IsVisible() and not HasAction(dest.action))
toy:GetScript('OnDragStart')(toy); tick()
local kind, cursorID = GetCursorInfo()
assert(kind == 'item' and cursorID == id)
HideUIPanel(CollectionsJournal); tick()
dest:GetScript('OnReceiveDrag')(dest); tick()
local actionKind, actionID = GetActionInfo(dest.action)
assert(actionKind == 'item' and actionID == id and HasAction(dest.action))
assert(GetCursorInfo() == nil)
assert(C_ActionBar.GetActionTexture(dest.action) and dest.icon:GetTexture(), 'missing action icon')
assert(hover(dest) == journal, 'action tooltip differs from toy journal')
-- R88h183 (70688 / 70707): original hover routes to the toy data producer.
local function checkData()
    local data = assert(C_TooltipInfo.GetAction(dest.action))
    local direct = assert(C_TooltipInfo.GetToyByItemID(id))
    assert(data.type == 19 and data.id == id and data.lines[1].type == 24)
    assert(direct.type == 19 and direct.id == id and direct.lines[1].leftText == title)
    assert(data.lines[1].leftText == title)
    return data
end
local function remaining(data)
    for _, line in ipairs(data.lines) do
        if line.type == 27 then return line.leftText end
    end
end
assert(not remaining(checkData()))
-- The text rounds down (answer 312 B).
A_Admin.SetItemCooldown(id, 35); tick()
assert(remaining(checkData()):find('34', 1, true))
A_Admin.AdvanceTime(10)
assert(remaining(checkData()):find('24', 1, true))
A_Admin.SetItemCooldown(id, 0)
assert(not remaining(checkData()))
