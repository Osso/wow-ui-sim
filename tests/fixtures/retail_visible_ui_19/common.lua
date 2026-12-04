local popup=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
A_Admin.SetManualClock(100)
local function tick() A_Admin.AdvanceTime(.4) end
local function send(msg)
    local edit=ChatFrame1EditBox
    ChatFrameUtil.OpenChat('',ChatFrame1)
    assert(edit:IsVisible())
    edit:SetText(msg)
    edit:GetScript('OnEnterPressed')(edit)
    tick()
    assert(edit:GetText()=='')
end
local function row(label)
    local frame=EnumerateFrames()
    while frame do
        if frame:IsVisible() and frame.fontString and frame.fontString:GetText()==label and frame.GetElementDescription and frame:IsObjectType('Button') then
            assert(frame:IsEnabled(),label)
            return frame
        end
        frame=EnumerateFrames(frame)
    end
    error('missing visible row '..label)
end
local function openMenu(label)
    PlayerFrame:Click('RightButton'); tick()
    local button=row(label)
    A_Admin.SetMouseOverFrame(button)
    if button:GetScript('OnMouseDown') then button:GetScript('OnMouseDown')(button,'LeftButton') end
    if button:GetScript('OnEnter') then button:GetScript('OnEnter')(button) end
    for i=1,3 do tick() end
end
