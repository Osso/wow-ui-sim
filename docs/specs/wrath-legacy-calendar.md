# Wrath legacy calendar projections

Wrath globals over the calendar model, not native-client evidence.

## What it must do

- [x] Publish CalendarGetDate before original GameTime.lua captures it; return weekday, month, monthDay, year from the supplied calendar date.
- [x] Publish CalendarGetNumPendingInvites from the supplied day rows. A change of the count fires `CALENDAR_UPDATE_PENDING_INVITES`, and the original clock button lights.
- [x] Original GameTime.xml OnLoad displays the existing default day; original PLAYER_ENTERING_WORLD clears empty invitations and glow state.

## How it works

- [Lua API](../lua-api.md)
- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

`src/lua_api/globals/real/wrath_calendar.rs`: the `Calendar*` globals.

## Tests asserting this spec

`tests/wrath_unmasked_calendar.rs`; shared pinned originals in `tests/wrath_unmasked_support/`.

## Known gaps (current cycle)

- [x] Original-consumer RED reaches GameTime.lua:247 and independently :157. Both tests pass in the d11a25154 sealed Wrath43 gate; both startup records disappear in the 22/30 → 18/24 delta. This remains a failing whole startup.
- [ ] The real server clock is unknown: the host supplies the date.

## Out of scope

Blizzard/vendor edits, native parity and full-profile acceptance.
