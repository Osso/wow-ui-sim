for _,entry in ipairs({{'Audit Guild',17,4,7,2024,12},{'Another Guild',23,10,11,2025,19}}) do
    local name,players,month,day,year,accounts=unpack(entry)
    A_Admin.SetGuildInfo(name,'Guild Master',players,month,day,year,accounts)
    local count=ChatFrame1:GetNumMessages()
    send('/guildinfo')
    assert(ChatFrame1:GetNumMessages() == count+2)
    assert(ChatFrame1:GetMessageInfo(count+1) == format(GUILD_NAME_TEMPLATE,name))
    assert(ChatFrame1:GetMessageInfo(count+2) == format(GUILD_INFO_TEMPLATE,month,day,year,players,accounts))
end
A_Admin.ClearGuild()
local count=ChatFrame1:GetNumMessages()
send('/guildinfo')
assert(ChatFrame1:GetNumMessages()==count)
assert(select('#', GuildInfo())==0)
