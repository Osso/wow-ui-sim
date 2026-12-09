A_Admin.SetManualClock(100)
local popup=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
local function tick() A_Admin.AdvanceTime(.4) end
tick()
ToggleCalendar(); tick()
local now=C_DateAndTime.GetCurrentCalendarTime()
local day
for i=1,42 do
    local f=_G['CalendarDayButton'..i]
    if f.day==now.monthDay and f.monthOffset==0 then day=f; break end
end
assert(day)
CalendarDayContextMenu_CreateEvent(day); tick()
assert(CalendarCreateEventFrame:IsVisible())
A_Admin.SetCalendarEventInvites(invites); tick()
local C=C_Calendar
local button=_G['CalendarCreateEventInviteList'..header..'SortButton']
assert(button:IsVisible())
C.EventSelectInvite(1)
local selected=C.EventGetInvite(1).guid
local function verify(first, second, reverse, criterion)
    local actual, direction=C.EventGetInviteSortCriterion()
    assert(actual==criterion and direction==reverse, 'sort direction: '..tostring(direction))
    assert(C.EventGetInvite(1).name==first and C.EventGetInvite(2).name==second, 'API invite order')
    assert(C.EventGetInvite(C.EventGetSelectedInvite()).guid==selected, 'selected invitation changed')
    local rows={}
    local f=EnumerateFrames()
    while f do
        if f:IsVisible() and f.inviteIndex and f.Name and f.Status then
            rows[#rows+1]={f:GetTop(),f.Name:GetText()}
        end
        f=EnumerateFrames(f)
    end
    table.sort(rows,function(a,b) return a[1]>b[1] end)
    assert(#rows==2 and rows[1][2]==first and rows[2][2]==second, 'visible invite order')
end
button:Click(); tick(); verify(low,high,false,button.criterion)
button:Click(); tick(); verify(high,low,true,button.criterion)
button:Click(); tick(); verify(low,high,false,button.criterion)
button:Click(); tick(); verify(high,low,true,button.criterion)
C.EventSortInvites(button.criterion,false); tick(); verify(high,low,true,button.criterion)
local other=_G['CalendarCreateEventInviteListClassSortButton']
assert(other:IsVisible())
other:Click(); tick(); verify(low,high,false,other.criterion)
C.EventSortInvites(button.criterion,true); tick(); verify(high,low,true,button.criterion)
