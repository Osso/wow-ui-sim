A_Admin.SetManualClock(100)
assert(C_AddOns.IsAddOnLoaded('Blizzard_MirrorTimer'))
local container = assert(MirrorTimerContainer)
A_Admin.FireEvent('MIRROR_TIMER_START', name, value, maximum, -1, false, name)
local timer = assert(container:GetActiveTimer(name))
local bar = timer.StatusBar
local minimum, max = bar:GetMinMaxValues()
assert(timer:IsVisible() and timer.Text:GetText() == name)
assert(minimum == 0 and max == maximum / 1000 and bar:GetValue() == value / 1000)
for _ = 1, 8 do A_Admin.AdvanceTime(.25) end
assert(bar:GetValue() == (value - 2000) / 1000,
    ('%s bar stayed at %s after two seconds, expected %s'):format(name, bar:GetValue(), (value - 2000) / 1000))
A_Admin.FireEvent('MIRROR_TIMER_PAUSE', name, true)
A_Admin.AdvanceTime(1)
assert(bar:GetValue() == (value - 2000) / 1000)
A_Admin.FireEvent('MIRROR_TIMER_PAUSE', name, false)
A_Admin.AdvanceTime(1)
assert(bar:GetValue() == (value - 3000) / 1000)
local beforeStart, beforeStop
local observer = CreateFrame('Frame')
observer:RegisterEvent('MIRROR_TIMER_START')
observer:RegisterEvent('MIRROR_TIMER_STOP')
observer:SetScript('OnEvent', function(_, event, timerName)
    if event == 'MIRROR_TIMER_START' then
        beforeStart = GetMirrorTimerProgress(timerName)
    else
        beforeStop = GetMirrorTimerProgress(timerName)
    end
end)
A_Admin.FireEvent('MIRROR_TIMER_START', name, value, maximum, -1, false, name)
assert(beforeStart == value - 3000 and GetMirrorTimerProgress(name) == value)
A_Admin.FireEvent('MIRROR_TIMER_STOP', name)
assert(beforeStop == value and not timer:IsVisible() and GetMirrorTimerProgress(name) == 0)
