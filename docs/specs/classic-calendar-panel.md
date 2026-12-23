# Classic and Wrath Calendar panel

## What it must do

- [ ] Mists, Era and Anniversary register the modeled `C_Calendar` surface and `CanEditGuildEvent`. VERIFIED: their `Blizzard_Calendar/Classic/Blizzard_Calendar.lua` and `CalendarDocumentation.lua` use them. INFERRED: Classic behavior equals the Retail model.
- [ ] The panel shows the month of the simulator's civil date and moves between months.
- [ ] The day menu and the create-event frame open without a Lua error (Mists, Era, Anniversary).
- [ ] Wrath: the panel opens, moves between months, selects a day, opens the day menu and closes. The legacy `Calendar*` globals in the inventory read the same state as `C_Calendar`. VERIFIED consumer: Wrath `Blizzard_Calendar.lua`. INFERRED: `CalendarGetEventIndex` and `CalendarContextGetEventIndex` return three zeros without a selection.
- [ ] Wrath `CalendarGetDayEvent` returns the 15 values that `Blizzard_Calendar.lua` unpacks for a supplied day record. UNKNOWN: native value types for holiday textures.

## Implementation inventory

- `src/c_api/c_calendar.rs`
- `src/lua_api/globals/guild_probes.rs`
- `src/lua_api/globals/real/wrath_calendar.rs`

## Tests asserting this spec

- `tests/classic_calendar_panel.rs`

## Known gaps

- [ ] The simulator supplies no Classic holidays, raid resets or events; the month grid is empty.
- [ ] A submitted event is not answered: no server reply is modeled.
- [ ] Wrath event creation and editing globals (`CalendarNewEvent`, `CalendarEventSet*`, `CalendarEventGetTextures`, `CalendarEventGetCalendarType`, `CalendarOpenEvent`, invite actions) are not registered; the "Create Event" menu item fails.
- [ ] Wrath has no `IsInArenaTeam`.
