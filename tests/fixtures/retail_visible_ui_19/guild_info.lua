for _,name in ipairs({'Audit Guild','Another Guild'}) do
    A_Admin.SetGuildInfo(name,'Guild Master',17)
    local count=ChatFrame1:GetNumMessages()
    send('/guildinfo')
    assert(ChatFrame1:GetNumMessages()>count)
    local found=false
    for i=count+1,ChatFrame1:GetNumMessages() do
        local text=ChatFrame1:GetMessageInfo(i)
        if text and text:find(name,1,true) then found=true end
    end
    assert(found)
end
