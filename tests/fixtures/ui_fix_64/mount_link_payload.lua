ToggleCollectionsJournal(1); tick(); ChatFrameUtil.OpenChat('', ChatFrame1); tick()
local edit = assert(ChatFrameUtil.GetActiveWindow())
local prefix = 'Mount: '
SetModifiedClick('CHATLINK', 'SHIFT')
SetModifiedClick('SPLITSTACK', 'CTRL')
local function insert_mount(spell)
    local row = assert(MountJournal.ScrollBox:FindFrameByPredicate(function(f) return f.spellID == spell end))
    assert(row:IsVisible() and row.DragButton:IsVisible())
    edit:SetText(prefix); edit:SetCursorPosition(#prefix)
    assert(edit:HasFocus())
    A_Admin.SetShiftKeyDown(true)
    assert(IsModifiedClick('CHATLINK'))
    row.DragButton:Click('LeftButton')
    A_Admin.SetShiftKeyDown(false)
    tick()
    return edit:GetText()
end
local function expected(spell, payload, name)
    if payload == nil then return prefix end
    return ('%s|cff71d5ff|Hmount:%d:%s|h[%s]|h|r'):format(prefix, spell, payload, name)
end
function checkMountLinks(firstPayload, secondPayload)
    local first, second = insert_mount(430), insert_mount(1064)
    assert(first == expected(430, firstPayload, 'Drink') and second == expected(1064, secondPayload, 'Chain Heal'),
           ('mount chat: first %q; second %q (expected payloads %s and %s)'):format(first, second, tostring(firstPayload), tostring(secondPayload)))
end
checkMountLinks('947:IIJIIs', '57899:')
