for _,input in ipairs({{'AuditLounge','Audit Leader'},{'OtherLounge','Other Leader'}}) do
    local channel,owner=unpack(input)
    assert(GetChannelName(channel)>0)
    local count=ChatFrame1:GetNumMessages()
    send('/owner '..channel)
    assert(ChatFrame1:GetNumMessages()>count)
    local found=false
    for i=count+1,ChatFrame1:GetNumMessages() do
        local text=ChatFrame1:GetMessageInfo(i)
        if text and text:find(owner,1,true) and text:find(channel,1,true) then found=true end
    end
    assert(found)
    assert(select('#', DisplayChannelOwner(channel)) == 0)
end
