local function click_chat_link(text)
    local chat = ChatFrame1
    assert(chat:IsVisible(), 'General chat is hidden')
    chat:AddMessage(text)
    chat:GetScript('OnHyperlinkClick')(chat, assert(text:match('|H(.-)|h')), text, 'LeftButton')
    tick()
end
