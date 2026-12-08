local spell = ActionButton1
local spellKind, spellID = GetActionInfo(spell.action)
assert(spellKind == 'spell' and spellID)
A_Admin.SetSpellCooldown(spellID, 35)
ActionButton_UpdateCooldown(spell)
assert(spell.cooldown:IsVisible() and spell.cooldown:GetCooldownDuration() == 35000)

A_Admin.ClearBags()
A_Admin.AddBagItem(0, 5, item, 1)
OpenBackpack()
tick()
local bagButton = bag(5)
local button = ActionButton12
A_Admin.ClearActionSlot(button.action)
A_Admin.FireEvent('ACTIONBAR_SLOT_CHANGED', button.action)
tick()
assert(button:IsVisible() and bagButton:IsVisible() and not HasAction(button.action))
bagButton:GetScript('OnDragStart')(bagButton, 'LeftButton')
button:GetScript('OnReceiveDrag')(button)
tick()
local kind, id = GetActionInfo(button.action)
assert(kind == 'item' and id == item and C_Container.GetContainerItemID(0, 5) == item)

A_Admin.SetItemCooldown(item, seconds)
tick()
ActionButton_UpdateCooldown(button)
local expected = seconds * 1000
assert(bagButton.Cooldown:GetCooldownDuration() == expected, 'backpack cooldown changed')
local actual = button.cooldown:GetCooldownDuration()
assert(button.cooldown:IsVisible() and actual == expected,
    ('action item %d expected %d ms; got %s'):format(item, expected, tostring(actual)))
A_Admin.AdvanceTime(seconds + 1)
ActionButton_UpdateCooldown(button)
assert(not button.cooldown:IsVisible() and button.cooldown:GetCooldownDuration() == 0,
    'action cooldown must clear after expiry')
