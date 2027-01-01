# Calendar request completion

What follows an accepted `AddEvent`, `UpdateEvent`, `ContextMenuEventPaste`, `ContextMenuEventRemove` or `RemoveEvent`. The submission rules are in [Calendar event submission](calendar-event-submission.md) and [Calendar copy, paste and removal](calendar-context-actions.md).

The native completion is UNKNOWN on all clients (clean-room answer 664). Every rule here is INFERRED from what the stock window needs (`Blizzard_Calendar.lua`, `CalendarCreateEventFrame_OnEvent` and `CalendarViewEventFrame_OnEvent`).

## What it must do

- [ ] INFERRED: an accepted request succeeds at the next timer pass. An error that ends the pending state before that pass cancels the request.
- [ ] INFERRED: the order is: the day list changes, `CALENDAR_UPDATE_EVENT_LIST`, `CALENDAR_UPDATE_PENDING_INVITES` when that count changed, the event for the window, `CALENDAR_ACTION_PENDING(false)`. `IsActionPending` is already false in all of these events.
- [ ] INFERRED: a new event gets its own event ID, the local player as creator, the status Confirmed and a row on its day. `CALENDAR_NEW_EVENT(false)` follows; the stock form closes only on this event.
- [ ] INFERRED: an update replaces the contents of the row and moves it to the new date.
- [ ] INFERRED: a paste makes a separate event of the local player on the target day, with the time of the copied event. `CALENDAR_NEW_EVENT(true)` follows.
- [ ] INFERRED: a removal deletes the row. `CALENDAR_CLOSE_EVENT` follows when that event was open.
- [ ] `OpenEvent` on a stored event makes it the edited event, without changes of an abandoned edit.
- [ ] A row stays on its date when `SetMonth` or `SetAbsMonth` changes the shown month.

## Implementation inventory

- `src/c_api/c_calendar/server_answer.rs`: the requests and their answers.
- `src/lua_api/env_runtime.rs`: the timer pass that delivers an answer.
- `crates/sim-social/src/c_api/c_calendar/selection.rs`: the edit record of an opened event.
- `src/c_api/c_calendar/civil.rs`: rows at a change of the shown month.

## Tests asserting this spec

- `tests/blizzard_calendar_loads.rs`: `calendar_created_event_shows_on_its_day_and_closes_the_form`, `calendar_own_event_opens_for_editing_and_keeps_the_update`, `calendar_pasted_event_is_a_separate_event`, `calendar_deleted_event_leaves_its_day_and_closes_the_form`.

## Known gaps (current cycle)

- [ ] Stored events are not saved between sessions, and no other player answers an invitation.
