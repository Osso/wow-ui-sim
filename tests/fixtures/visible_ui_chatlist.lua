submit('/join AuditExpedition')
submit('/join AuditOutriders')
assert(GetChannelName('AuditExpedition') > 0 and GetChannelName('AuditOutriders') > 0)
local function listed(command)
    local before = ChatFrame1:GetNumMessages()
    submit(command)
    A_Admin.AdvanceTime(.2)
    assert(ChatFrame1:GetNumMessages() > before, 'no list response for ' .. command)
    return ChatFrame1:GetMessageInfo(ChatFrame1:GetNumMessages())
end
local all = listed('/chatlist')
assert(all:find('AuditExpedition', 1, true) and all:find('AuditOutriders', 1, true))
for _, name in ipairs({'AuditExpedition', 'AuditOutriders'}) do
    local row = listed('/chatlist ' .. name)
    assert(row:find(name, 1, true) and row:find(UnitName('player'), 1, true), row)
end
