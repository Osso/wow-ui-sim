A_Admin.SetManualClock(100)
ToggleCollectionsJournal(1); A_Admin.AdvanceTime(.3)
ChatFrameUtil.OpenChat('', ChatFrame1); A_Admin.AdvanceTime(.3)
local edit = assert(ChatFrameUtil.GetActiveWindow())
SetModifiedClick('CHATLINK', 'SHIFT')
SetModifiedClick('SPLITSTACK', 'CTRL')
local function link(spell, click)
    local row = assert(MountJournal.ScrollBox:FindFrameByPredicate(function(frame) return frame.spellID == spell end))
    local button = click == 'drag' and row.DragButton or row
    assert(button:IsVisible() and button:IsEnabled())
    edit:SetText('')
    A_Admin.SetShiftKeyDown(true)
    assert(IsModifiedClick('CHATLINK'))
    button:Click('LeftButton')
    A_Admin.SetShiftKeyDown(false)
    A_Admin.AdvanceTime(.3)
    return edit:GetText()
end
local horse, palomino = link(458, 'drag'), link(23227, 'row')
assert(horse == '|cff71d5ff|Hmount:458:947:IIJIIs|h[Brown Horse]|h|r' and
    palomino == '|cff71d5ff|Hmount:23227:812:|h[Swift Palomino]|h|r',
    ('Forever mount chat payloads: %q and %q'):format(horse, palomino))
