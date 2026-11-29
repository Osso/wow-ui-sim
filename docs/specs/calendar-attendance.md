# Calendar attendance

Retail and Forever use the day-event record selected by `ContextMenuSelectEvent` or `OpenEvent` for the respective response APIs. `A_Admin.SetCalendarDayEventRows(offsetMonths, monthDay, json)` supplies the ordered calendar day records (existing `CalendarDayEventRecord` fields); it replaces only that day's records.

INFERRED best-guess behavior: Available applies to a normal invitation, Signedup to a signup invitation, Declined and Tentative to either. A locked event, creator-owned invitation, unresolved selection or pending action rejects changes. Removing an invitation removes the selected row. Responses update status and clear the pending marker. Local changes publish the calendar event and invite update events. `IsEventOpen` reports a resolved open selection or a new local draft. No live server request is sent.

Sources: both pinned `CalendarDocumentation.lua` declarations at 134, 148, 152, 156, 160, 192, 223, 506, 521, 786; `CalendarConstantsDocumentation.lua` at 216 and 241; [Calendar API](https://warcraft.wiki.gg/wiki/C_Calendar), [GetEventInfo](https://warcraft.wiki.gg/wiki/API_C_Calendar.GetEventInfo). The runtime-selected `Blizzard_Calendar/Mainline/Blizzard_Calendar.lua` uses the context responses at 2044–2061 and open-event responses at 2900–2925.
