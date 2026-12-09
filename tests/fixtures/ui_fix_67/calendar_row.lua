assert(GameTimeFrame:IsVisible())
GameTimeFrame:Click()
tick()
assert(CalendarFrame:IsVisible() and C_AddOns.IsAddOnLoaded('Blizzard_Calendar'))
local row
for index = 1, 42 do
    local button = assert(_G['CalendarDayButton'..index])
    if button:IsVisible() and button.day == day and button.monthOffset == 0 then
        row = button.firstEventButton
        break
    end
end
assert(row and row:IsVisible() and _G[row:GetName()..'Text1']:GetText() == title)
row:Click('LeftButton')
assert_open()
assert(observed == 1, 'event selection was not readable during the notification')
assert(not C.OpenEvent(0, day, 2), 'nonexistent row was accepted')
assert_open()
assert(observed == 1, 'nonexistent row published a notification')
