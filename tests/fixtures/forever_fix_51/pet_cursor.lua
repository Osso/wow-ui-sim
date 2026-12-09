SetCVar('lockActionBars', '1')
SetModifiedClick('PICKUPACTION', 'SHIFT')
A_Admin.SetShiftKeyDown(true)
A_Admin.AdvanceTime(.6)
local button = PetActionBar.actionButtons[slot]
assert(button:IsVisible() and button.icon:GetTexture(), 'pet spell is not visible')
button:GetScript('OnDragStart')(button, 'LeftButton')
local arity = select('#', GetCursorInfo())
local kind, action, book, resolved = GetCursorInfo()
assert(arity == 4 and kind == 'petaction' and action == actionID and book == 0 and resolved == nil,
    ('pet cursor slot %d: arity=%d type=%s action=%s book=%s resolved=%s'):format(
        slot, arity, tostring(kind), tostring(action), tostring(book), tostring(resolved)))
