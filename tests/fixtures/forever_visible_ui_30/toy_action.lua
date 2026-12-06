local function tick() A_Admin.AdvanceTime(.4) end
local function hover(button)
    assert(button:IsVisible())
    GameTooltip:Hide(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button, true); tick()
    assert(GameTooltip:IsVisible(), 'missing tooltip for '..title)
    assert(GameTooltip:NumLines() >= 3)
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
local _, _, icon = C_ToyBox.GetToyInfo(id)
assert(C_ActionBar.GetActionTexture(dest.action) == icon and dest.icon:GetTexture())
assert(hover(dest) == journal, 'action tooltip differs from toy journal')
local data = C_TooltipInfo.GetAction(dest.action)
assert(data and data.lines[1].leftText == title)
