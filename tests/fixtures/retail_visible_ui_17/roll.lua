local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if pop then pop:GetButton2():Click() end
A_Admin.SetManualClock(100)
local f, e = ChatFrame1, ChatFrame1EditBox
local function submit(text)
    local previous = f:GetNumMessages()
    ChatFrameUtil.OpenChat('', f)
    assert(e:IsVisible())
    e:SetText(text)
    assert(e:GetScript('OnEnterPressed'))(e)
    A_Admin.AdvanceTime(.3)
    assert(f:GetNumMessages() > previous)
    return f:GetMessageInfo(f:GetNumMessages())
end
for _, range in ipairs({{1, 100}, {5, 10}}) do
    local min, max = unpack(range)
    local text = submit(('/roll %d-%d'):format(min, max))
    local roll, low, high = text:match('rolls (%d+) %((%d+)-(%d+)%)')
    roll = assert(tonumber(roll))
    assert(tonumber(low) == min and tonumber(high) == max and roll >= min and roll <= max)
end
