A_Admin.SetManualClock(100)
assert(C_AddOns.IsAddOnLoaded('Blizzard_MirrorTimer'))
local container = assert(MirrorTimerContainer)
A_Admin.FireEvent('MIRROR_TIMER_START', name, value, maximum, -1, 0, name)
local timer = assert(container:GetActiveTimer(name))
local bar = timer.StatusBar
local minimum, max = bar:GetMinMaxValues()
assert(timer:IsVisible() and timer.Text:GetText() == name)
assert(minimum == 0 and max == maximum / 1000 and bar:GetValue() == value / 1000)
for _ = 1, 8 do A_Admin.AdvanceTime(.25) end
assert(bar:GetValue() == (value - 2000) / 1000,
    ('%s bar was %s after two seconds, expected %s'):format(name, bar:GetValue(), (value - 2000) / 1000))
local beforeStart, beforeStop, pauseByte
local observer = CreateFrame('Frame')
observer:RegisterEvent('MIRROR_TIMER_START')
observer:RegisterEvent('MIRROR_TIMER_STOP')
observer:RegisterEvent('MIRROR_TIMER_PAUSE')
observer:SetScript('OnEvent', function(_, event, timerName, arg)
    if event == 'MIRROR_TIMER_START' then
        beforeStart = GetMirrorTimerProgress(timerName)
    elseif event == 'MIRROR_TIMER_STOP' then
        beforeStop = GetMirrorTimerProgress(timerName)
    else
        pauseByte = arg
    end
end)
A_Admin.FireEvent('MIRROR_TIMER_PAUSE', name, 1)
A_Admin.AdvanceTime(1)
assert(pauseByte == 1 and bar:GetValue() == (value - 3000) / 1000)
A_Admin.FireEvent('MIRROR_TIMER_PAUSE', name, 0)
A_Admin.AdvanceTime(1)
assert(pauseByte == 0 and bar:GetValue() == (value - 4000) / 1000)
A_Admin.FireEvent('MIRROR_TIMER_START', name, 250, maximum, -1, 0, name)
assert(beforeStart == value - 4000 and bar:GetValue() == .25)
A_Admin.AdvanceTime(.5)
assert(timer:IsVisible() and bar:GetValue() == 0 and GetMirrorTimerProgress(name) == -250)
A_Admin.FireEvent('MIRROR_TIMER_STOP', name)
assert(beforeStop == -250 and not timer:IsVisible() and GetMirrorTimerProgress(name) == 0)
