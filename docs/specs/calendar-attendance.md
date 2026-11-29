# Calendar attendance

Retail and Forever use the day-event record selected by `ContextMenuSelectEvent` or `OpenEvent` for the respective response APIs. `A_Admin.SetCalendarDayEventRows(offsetMonths, monthDay, json)` supplies the ordered calendar day records (existing `CalendarDayEventRecord` fields); it replaces only that day's records.

INFERRED best-guess behavior: Available applies to a normal invitation, Signedup to a signup invitation, Declined and Tentative to either. A locked event, creator-owned invitation, unresolved selection or pending action rejects changes. Removing an invitation removes the selected row. Responses update status and clear the pending marker. Local changes publish the calendar event and invite update events. `IsEventOpen` reports a resolved open selection or a new local draft. No live server request is sent.

Sources: both pinned `CalendarDocumentation.lua` declarations at 134, 148, 152, 156, 160, 192, 223, 506, 521, 786; `CalendarConstantsDocumentation.lua` at 216 and 241; [Calendar API](https://warcraft.wiki.gg/wiki/C_Calendar), [GetEventInfo](https://warcraft.wiki.gg/wiki/API_C_Calendar.GetEventInfo). The runtime-selected `Blizzard_Calendar/Mainline/Blizzard_Calendar.lua` uses the context responses at 2044–2061 and open-event responses at 2900–2925.

## Invitation directory and event reads

`A_Admin.SetCalendarInviteDirectory(json)` supplies candidate records with an `invite` (CalendarInviteRecord), optional `clubId`, and `rankOrder`. Exact case-insensitive names, level bounds, club identity and rank bounds select candidates. A draft owner can append unique GUIDs; pending requests, locked events and announcements cannot send invitations. New drafts can be added when the owner has authority and no action is pending. Names are ready when all supplied invitations have names.

`A_Admin.SetCalendarEventDetails(eventID,json)` supplements a day record with description, creator, repeatOption, maxSize, textureIndex, lockoutTime, isAutoApprove, and communityName. `GetEventInfo` projects the selected day and supplied details. Guild news reads the guild event subset of supplied club events. Calendar open publishes the cached event list; date limits use the existing submission policy's calendar bounds. The default guild filter is the full level range and first rank, as in the prior compatibility scenario.

INFERRED best guess from the same generated Calendar declarations (15, 24, 33, 364, 562, 598, 624, 674, 683, 732, 795, 808, 820), the wiki Calendar API index, and `Blizzard_Calendar` lines 702, 1140, 1784–1794, 2744, 2780, 3097, 3930–3965, 4077, 4148–4241; guild event consumer `Blizzard_Communities/GuildNews.lua:83,108`.
