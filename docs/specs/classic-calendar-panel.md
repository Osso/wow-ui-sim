# Classic and Wrath Calendar panel

## What it must do

- [ ] Mists, Era and Anniversary register the modeled `C_Calendar` surface and `CanEditGuildEvent`. VERIFIED: their `Blizzard_Calendar/Classic/Blizzard_Calendar.lua` and `CalendarDocumentation.lua` use them. INFERRED: Classic behavior equals the Retail model.
- [ ] The panel shows the month of the simulator's civil date and moves between months.
- [ ] The day menu and the create-event frame open without a Lua error (Mists, Era, Anniversary).
- [ ] Wrath: the panel opens, moves between months, selects a day, opens the day menu and closes. The legacy `Calendar*` globals in the inventory read the same state as `C_Calendar`. VERIFIED consumer: Wrath `Blizzard_Calendar.lua`. INFERRED: `CalendarGetEventIndex` and `CalendarContextGetEventIndex` return three zeros without a selection.
- [ ] Wrath: "Create Event" opens the create frame and its button submits the draft. The editor globals write the `C_Calendar` draft; Wrath type and status indices are one higher than the enums. `C_Calendar` gains no members on Wrath.
- [ ] Wrath `CalendarGetDayEvent` returns the 15 values that `Blizzard_Calendar.lua` unpacks for a supplied day record. UNKNOWN: native value types for holiday textures.

## Implementation inventory

- `src/c_api/c_calendar.rs`
- `src/lua_api/globals/guild_probes.rs`
- `src/lua_api/globals/real/wrath_calendar.rs`
- `src/c_api/c_calendar/wrath_editor.rs`

## Tests asserting this spec

- `tests/classic_calendar_panel.rs`

## Known gaps

- [ ] The simulator supplies no Classic holidays, raid resets or events; the month grid is empty.
- [ ] A submitted event is not answered: no server reply is modeled.
- [ ] Wrath cannot open an existing event: `CalendarOpenEvent`, `CalendarGetEventInfo`, `CalendarEventGetStatusOptions`, `CalendarEventGetInviteResponseTime` and the answer actions are not registered.
- [x] Wrath `IsInArenaTeam` tells whether the player has an [arena team](wrath-arena-teams.md).
