A_Admin.ClearInbox()
A_Admin.AddMail('Quartermaster', 'Letter', 'A note', 0, {})
A_Admin.AddMail('Quartermaster', 'Allowance', 'A note', 12345, {})
A_Admin.OpenMailbox(); A_Admin.AdvanceTime(.9)
assert(MailFrame:IsVisible())
local observed = {}
for i, subject in ipairs({'Letter', 'Allowance'}) do
    local row = assert(_G['MailItem' .. i .. 'Button'])
    assert(_G['MailItem' .. i .. 'Subject']:GetText() == subject and row:IsVisible())
    GameTooltip:Hide(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(row)
    row:GetScript('OnEnter')(row, true)
    A_Admin.AdvanceTime(.9)
    local first = GameTooltip:GetLeftLine(1)
    observed[#observed + 1] = ('%s:%s'):format(subject, tostring(first and first:GetText()))
end
local actual = table.concat(observed, ', ')
assert(actual == 'Letter:nil, Allowance:' .. ENCLOSED_MONEY, 'inbox hover headings = ' .. actual)
for i = 1, 2 do
    assert(select('#', GetInboxHeaderInfo(i)) == 15 and select(8, GetInboxHeaderInfo(i)) == nil)
end
