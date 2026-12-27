SetCVar('lockActionBars', '1')
assert(Settings.GetValue('lockActionBars'), 'action bars must be locked')
SetModifiedClick('PICKUPACTION', 'SHIFT')
A_Admin.SetShiftKeyDown(true)
-- PetActionBar.lua:69 shows the bar only for a pet.
A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 10, healthMax = 100 })
local function supply(slot, id)
    local spell = assert(C_Spell.GetSpellInfo(id))
    A_Admin.SetPetActionSlot(slot, spell.name, tostring(spell.iconID), id)
    return spell.iconID
end
local firstIcon = supply(source, firstID)
local secondIcon = supply(destination, secondID)
A_Admin.AdvanceTime(.6)
local first = PetActionBar.actionButtons[source]
local second = PetActionBar.actionButtons[destination]
local function matches(button, slot, id, icon)
    return button:IsVisible() and button.icon:IsVisible() and button.icon:GetTexture() == icon
        and select(7, GetPetActionInfo(slot)) == id
end
assert(matches(first, source, firstID, firstIcon) and matches(second, destination, secondID, secondIcon),
    'original pet slot pair not visible before drag')
assert(IsModifiedClick('PICKUPACTION') and GetCursorInfo() == nil)
first:GetScript('OnDragStart')(first, 'LeftButton')
local held = GetCursorInfo()
second:GetScript('OnReceiveDrag')(second)
A_Admin.AdvanceTime(.6)
local moved = matches(second, destination, firstID, firstIcon)
local exchanged = matches(first, source, secondID, secondIcon)
local after = GetCursorInfo()
assert(held == 'petaction' and moved and exchanged and after == nil,
    ('pet transfer %d→%d: held=%s moved=%s exchanged=%s after=%s'):format(
        source, destination, tostring(held), tostring(moved), tostring(exchanged), tostring(after)))
