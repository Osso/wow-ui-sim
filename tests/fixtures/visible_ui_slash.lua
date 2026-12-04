A_Admin.SetManualClock(100)
local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if pop then pop:GetButton2():Click() end
local function submit(command)
    ChatFrameUtil.OpenChat(command, ChatFrame1)
    local edit = assert(ChatFrameUtil.GetActiveWindow())
    assert(edit:IsVisible() and edit:GetText() == command)
    assert(edit:GetScript('OnEnterPressed'))(edit)
    assert(not edit:IsVisible() and edit:GetText() == '')
end
