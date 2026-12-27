ToggleCollectionsJournal(1); tick()
local function place(spell, id, slot)
    local row = assert(MountJournal.ScrollBox:FindFrameByPredicate(function(f) return f.spellID == spell end))
    assert(row:IsVisible())
    row.DragButton:Click('LeftButton')
    assert(GetCursorInfo() == 'mount')
    local button = _G['ActionButton'..slot]
    button:GetScript('OnReceiveDrag')(button); tick()
    local kind, token = GetActionInfo(slot)
    assert(kind == 'summonmount' and token == id)
end
place(458, 6, 1)
place(23227, 91, 2)
ToggleCollectionsJournal(1); tick()
function click(button)
    assert(button:IsVisible() and button:IsEnabled())
    local handler = assert(button:GetScript('OnClick'))
    handler(button, 'LeftButton', true); handler(button, 'LeftButton', false)
end
function waitForCast(name)
    assert(not IsMounted() and UnitCastingInfo('player') == name, 'no cast of '..name)
    A_Admin.AdvanceTime(3)
end
function checkSwitch(active, other)
    assert(IsMounted() and select(4, C_MountJournal.GetMountInfoByID(active)), 'not on mount '..active)
    assert(not select(4, C_MountJournal.GetMountInfoByID(other)))
end
click(ActionButton1); waitForCast('Brown Horse')
--@ the cast ends
checkSwitch(6, 91)
click(ActionButton2); waitForCast('Swift Palomino')
--@ the cast ends
checkSwitch(91, 6)
UseAction(1); waitForCast('Brown Horse')
--@ the cast ends
checkSwitch(6, 91)
