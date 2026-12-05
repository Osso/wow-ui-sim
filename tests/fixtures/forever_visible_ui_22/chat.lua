local function tick() A_Admin.AdvanceTime(.4) end
local function send(text)
    ChatFrameUtil.OpenChat(text,ChatFrame1); tick()
    local e=assert(ChatFrameUtil.GetActiveWindow())
    assert(e:IsVisible() and e:GetText()==text)
    e:GetScript('OnEnterPressed')(e); tick()
    assert(e:GetText()=='', 'command did not clear '..text)
end
