# Classic Calendar panel

## What it must do

- [ ] Mists, Era and Anniversary register the modeled `C_Calendar` surface and `CanEditGuildEvent`. VERIFIED: their `Blizzard_Calendar/Classic/Blizzard_Calendar.lua` and `CalendarDocumentation.lua` use them. INFERRED: Classic behavior equals the Retail model.
- [ ] The panel shows the month of the simulator's civil date and moves between months.
- [ ] The day menu and the create-event frame open without a Lua error.

## Implementation inventory

- `src/c_api/c_calendar.rs`
- `src/lua_api/globals/guild_probes.rs`

## Tests asserting this spec

- `tests/classic_calendar_panel.rs`

## Known gaps

- [ ] The simulator supplies no Classic holidays, raid resets or events; the month grid is empty.
- [ ] A submitted event is not answered: no server reply is modeled.
- [ ] Wrath uses legacy `Calendar*` globals, which are not registered; the panel does not open.
