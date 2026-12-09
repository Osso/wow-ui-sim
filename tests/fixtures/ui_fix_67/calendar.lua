local C=C_Calendar
local now = C_DateAndTime.GetCurrentCalendarTime()
local weekday=(now.weekday+day-now.monthDay-1)%7+1
local rows=('[{"eventId":"%d","title":"%s","calendarType":"PLAYER","isCustomTitle":true,"sequenceType":"","inviteType":0,"inviteStatus":0,"startTime":{"year":%d,"month":%d,"monthDay":%d,"weekday":%d,"hour":18},"endTime":{"year":%d,"month":%d,"monthDay":%d,"weekday":%d,"hour":20}}]'):format(eventID,title,now.year,now.month,day,weekday,now.year,now.month,day,weekday)
A_Admin.SetCalendarDayEventRows(0,day,rows)
A_Admin.SetCalendarEventDetails(tostring(eventID),('{"description":"%s briefing","creator":"Expedition Leader","maxSize":20}'):format(title))
local function assert_open()
    assert(CalendarFrame:IsVisible() and C_AddOns.IsAddOnLoaded('Blizzard_Calendar'))
    local info = assert(C.GetEventInfo())
    assert(C.IsEventOpen() and info.title == title and info.description == title .. ' briefing')
    assert(CalendarViewEventFrame:IsVisible(), 'selected event details did not open')
    assert(CalendarViewEventTitle:GetText() == title, 'wrong visible event title')
end

local observed = 0
local listener = CreateFrame('Frame')
listener:RegisterEvent('CALENDAR_OPEN_EVENT')
listener:SetScript('OnEvent', function(_, _, eventType)
    local index = C.GetEventIndex()
    local details = C.GetEventInfo()
    if eventType == 'PLAYER' and index and index.monthDay == day and details and details.title == title then
        observed = observed + 1
    end
end)
