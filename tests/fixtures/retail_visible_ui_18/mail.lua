A_Admin.SetManualClock(100)
local function add(sender)
    A_Admin.AddMail(sender, 'Fixture delivery', 'Body', 0, {}, 30)
    A_Admin.FireEvent('UPDATE_PENDING_MAIL')
    for _ = 1, 5 do A_Admin.AdvanceTime(.4) end
end
local function mailFrame()
    local frame = EnumerateFrames()
    while frame do
        if frame.MailIcon and frame.MailIcon:IsVisible() and frame.OnEnter == MiniMapMailFrameMixin.OnEnter then return frame end
        frame = EnumerateFrames(frame)
    end
    error('Original minimap envelope not visible')
end
local function tooltipContains(sender)
    local frame = mailFrame()
    local enter = assert(frame:GetScript('OnEnter'))
    enter(frame)
    assert(GameTooltip:IsOwned(frame) and GameTooltip:IsShown())
    for index = 1, GameTooltip:NumLines() do
        local line = GameTooltip:GetLeftLine(index)
        if line and (line:GetText() or ''):find(sender, 1, true) then return end
    end
    error('Sender absent from original mail tooltip: ' .. sender)
end
add('Audit Mara')
tooltipContains('Audit Mara')
add('Audit Jasper')
tooltipContains('Audit Jasper')
