local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if pop then pop:GetButton2():Click() end
A_Admin.SetManualClock(100)
local f = ChatFrame1
for _, range in ipairs({{7, 7}, {19, 19}}) do
    local previous = f:GetNumMessages()
    local cmd = ('/roll %d %d'):format(unpack(range))
    ChatFrameUtil.OpenChat(cmd, f)
    A_Admin.AdvanceTime(.6)
    local e = ChatFrameUtil.GetActiveWindow()
    assert(e and e:IsVisible() and e:GetText() == cmd)
    assert(e:GetScript('OnEnterPressed'))(e)
    A_Admin.AdvanceTime(.6)
    assert(e:GetText() == '')
    assert(f:GetNumMessages() > previous)
    local text = f:GetMessageInfo(f:GetNumMessages())
    local roll, min, max = text:match('rolls (%d+) %((%d+)-(%d+)%)')
    assert(tonumber(min) == range[1] and tonumber(max) == range[2] and tonumber(roll) == range[1], text)
end
