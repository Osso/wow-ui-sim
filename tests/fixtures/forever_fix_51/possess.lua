SetCVar('UberTooltips', '1')
A_Admin.SetPossessActionSlot(2, [[Interface\Icons\Ability_Hunter_BeastCall]], 883, true)
A_Admin.SetPossessBarVisible(true)
A_Admin.FireEvent('UPDATE_POSSESS_BAR')
local first, cancel = unpack(PossessActionBar.actionButtons)
local function hover(button)
    assert(button:IsVisible(), 'possess hover button is not visible')
    button:GetScript('OnEnter')(button, true)
end
assert(C_TooltipInfo.GetPossession(1) == nil, 'empty slot published a tooltip')
hover(cancel)
assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText() == CANCEL)
cancel:GetScript('OnLeave')(cancel)
for _, row in ipairs(inputs) do
    local id, path, icon, title = unpack(row)
    A_Admin.SetPossessActionSlot(1, path, id, true)
    A_Admin.FireEvent('UPDATE_POSSESS_BAR')
    local _, displayedSpell, enabled = GetPossessInfo(1)
    assert(enabled and displayedSpell == id and first.icon:IsVisible() and first.icon:GetTexture() == icon,
        'original possess icon does not show spell '..id)
    hover(first)
    local shownTitle = GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText()
    assert(shownTitle == title and GameTooltip:GetOwner() == first,
        'original possess tooltip for '..id..': '..tostring(shownTitle))
    first:GetScript('OnLeave')(first)
end
