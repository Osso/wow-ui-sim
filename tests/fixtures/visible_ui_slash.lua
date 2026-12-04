local function submit(command)
    ChatFrameUtil.OpenChat(command, ChatFrame1)
    A_Admin.AdvanceTime(.2)
    local edit = assert(ChatFrameUtil.GetActiveWindow(), 'no edit box for ' .. command)
    assert(edit:IsVisible() and edit:GetText() == command, 'draft missing for ' .. command)
    assert(edit:GetScript('OnEnterPressed'))(edit)
    assert(edit:GetText() == '', 'draft not cleared: ' .. command)
end
