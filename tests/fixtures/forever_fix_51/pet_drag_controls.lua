SetCVar('lockActionBars', '1')
assert(Settings.GetValue('lockActionBars'), 'action bars must be locked')
SetModifiedClick('PICKUPACTION', 'SHIFT')
A_Admin.SetShiftKeyDown(false)
-- PetActionBar.lua:69 shows the bar only for a pet.
A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 10, healthMax = 100 })
local spell = assert(C_Spell.GetSpellInfo(2649))
A_Admin.SetPetActionSlot(1, spell.name, tostring(spell.iconID), spell.spellID)
A_Admin.AdvanceTime(.6)
local button = PetActionBar.actionButtons[1]
local function assertUnchanged()
    assert(button:IsVisible() and button.icon:GetTexture() == spell.iconID, 'pet spell is not visible')
    assert(select(7, GetPetActionInfo(1)) == spell.spellID, 'pet slot changed')
end
local function assertLockedDrag()
    assert(not IsModifiedClick('PICKUPACTION') and GetCursorInfo() == nil)
    button:GetScript('OnDragStart')(button, 'LeftButton')
    assert(GetCursorInfo() == nil, 'locked, unmodified drag picked up an action')
end
local function assertEmptyRelease()
    assert(GetCursorInfo() == nil)
    button:GetScript('OnReceiveDrag')(button)
    assert(GetCursorInfo() == nil, 'empty cursor release picked up an action')
end
local function assertNonPetRelease()
    C_Spell.PickupSpell(116)
    local kind, id = GetCursorInfo()
    assert(kind == 'spell' and id == 116)
    button:GetScript('OnReceiveDrag')(button)
    local afterKind, afterID = GetCursorInfo()
    assert(afterKind == kind and afterID == id, 'non-pet cursor changed on release')
end
assertUnchanged()
