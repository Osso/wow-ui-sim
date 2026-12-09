Calendar invite editing extends the existing editable calendar event on Retail and Forever. Behavior is a best-guess local model; no live calendar service is contacted.

## What it must do

- [ ] Report edit authority using the editable event's existing permission model and pending state from the existing calendar action policy.
- [ ] Select an invitation by its one-based row; preserve identity when the sort order changes.
- [ ] Sort rows by name, class, or status in either direction. VERIFIED R88h254: true toggles the stored direction bit, false preserves it, and either clears bits for the other criteria.
- [ ] Permit authorized editors to change RSVP status or moderator status, or remove an invitation by row or GUID. Do not remove or demote the creator.

## Sources

VERIFIED declarations, both pinned profiles: `Blizzard_APIDocumentationGenerated/CalendarDocumentation.lua`:197, 214, 375, 385, 395, 441, 456, 511, 778. INFERRED edit behavior from `Blizzard_Calendar/Mainline/Blizzard_Calendar.lua`:2684-2685, 3152, 3173, 3887-3899, and the existing editable calendar model. Server acknowledgment timing is not established. R88h254 establishes Retail direction-bit semantics and selected-invite identity lookup; edit acknowledgment and tie ordering remain UNKNOWN.

## How it works

- [Calendar editable event reads](calendar-editable-event-reads.md)

Warcraft Wiki: https://warcraft.wiki.gg/wiki/API_C_Calendar.EventSortInvites and https://warcraft.wiki.gg/wiki/C_Calendar . The pinned original UI supplies the allowed sort criteria. Both profiles select `[Family]\Blizzard_Calendar.lua` from `Blizzard_Calendar.toc` (Retail line 7; Forever line 9).

## Implementation inventory

- `src/c_api/c_calendar/invite_actions.rs`: local mutation and supplied invite rows.
- `A_Admin.SetCalendarActionPending(bool)`: supplies the server pending-state transition.
- `A_Admin.SetCalendarEventInvites(json)`: replaces the current editable event's invite rows with a host-supplied array of camelCase `CalendarInviteRecord` values. Requires an existing editable event.

## Tests asserting this spec

- `calendar_invite_edits_follow_selected_rows` and `calendar_pending_reflects_server_observation` (lib)
- `calendar_invite_sort_button_reorders_supplied_rows` (integration, both modern profiles)

## Out of scope

Server networking and acknowledgment timing.
