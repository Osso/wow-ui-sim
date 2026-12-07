A_Admin.ClearInbox()
A_Admin.AddMail('Smith', 'Eight bars', '', 0, {{item_id=2840, count=8}})
A_Admin.AddMail('Smith', 'Seventeen bars', '', 0, {{item_id=2840, count=17}, {item_id=159, count=2}})
A_Admin.OpenMailbox(); A_Admin.AdvanceTime(.9)
assert(MailFrame:IsVisible())
local observed = {}
for i, subject in ipairs({'Eight bars', 'Seventeen bars'}) do
    local row = assert(_G['MailItem' .. i .. 'Button'])
    assert(_G['MailItem' .. i .. 'Subject']:GetText() == subject and row:IsVisible())
    observed[#observed + 1] = tostring(row.Count:IsVisible() and row.Count:GetText())
end
local actual = table.concat(observed, ', ')
assert(actual == '8, 17', 'visible envelope stack badges = ' .. actual)
