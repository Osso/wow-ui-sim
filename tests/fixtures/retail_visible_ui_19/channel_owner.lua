for _,channel in ipairs({'AuditLounge','OtherLounge'}) do
    JoinChannelByName(channel); tick()
    assert(GetChannelName(channel)>0)
    local count=ChatFrame1:GetNumMessages()
    send('/owner '..channel)
    assert(ChatFrame1:GetNumMessages()>count)
    local found=false
    for i=count+1,ChatFrame1:GetNumMessages() do
        local text=ChatFrame1:GetMessageInfo(i)
        if text and text:find(UnitName('player'),1,true) and text:find(channel,1,true) then found=true end
    end
    assert(found)
end
