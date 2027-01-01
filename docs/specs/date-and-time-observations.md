# Date and time observations

Every client but Wrath uses the host-supplied clock and Gregorian arithmetic in `C_DateAndTime`. The observation is independent of the displayed calendar month and regional reset schedule.

## What it must do

- [x] `A_Admin.SetDateAndTimeObservation(serverTimeLocal, epochOffsetMinutes)` atomically supplies two integers: seconds in the range 0–2^53−1 and a civil-time offset in minutes in the range −1440–1440. Both default to zero. This is scenario state, not a native timezone or network clock discovery policy.
- [x] `C_DateAndTime.GetServerTimeLocal()` returns the supplied seconds; the original Club Finder expiration utility must distinguish different supplied times.
- [x] `GetCalendarTimeFromEpoch(epoch)` maps the supplied nonnegative, exactly representable integer microseconds since the Unix epoch to a `CalendarTime` at the supplied fixed offset, including the correct Gregorian weekday.
- [x] `AdjustTimeByDays(date, days)` and `AdjustTimeByMinutes(date, minutes)` shift valid civil dates by integer days or minutes, including leap days and year boundaries. Weekday is derived from the resulting date. Whole-number offsets in the signed 32-bit range are supported by the simulator.

VERIFIED (captured name lists of the clients): Mists, Era and Anniversary have the four functions and the two reset countdowns, but not `GetWeeklyResetStartTime` and `AdjustTimeByMonths`; 3.3.5 has no `C_DateAndTime`. INFERRED: they use the same arithmetic.

VERIFIED declaration: both pinned `Blizzard_APIDocumentationGenerated/DateAndTimeDocumentation.lua:11,27,75,117` declare the four functions. Both `ClubDocumentation.lua:1851` document the message identifier epoch in microseconds. `Blizzard_Communities/CommunitiesChatFrame.lua:450` passes it to the epoch converter; `ClubFinder.lua:2267–2270` (Retail) and `:2264–2267` (Forever) subtract an application timestamp from the local time and divide by seconds per day. INFERRED: the simulator uses the explicit fixed offset, not a native DST calculation. No native behavior claim is made for fractional deltas, invalid dates, unsupported integer precision, daylight-saving transitions or clock synchronization.

## How it works

- [Calendar and date-time implementation](../wiki/systems/calendar.md)

## Implementation inventory

- `src/c_api/c_date_and_time.rs` — existing calendar comparison and reset schedule, registration by client.
- `src/c_api/c_date_and_time/civil_arithmetic.rs` — civil arithmetic and host observation.
- `crates/sim-base/src/lua_api/state/sim_state.rs` — per-session observation.

## Tests asserting this spec

- `tests/c_map_api.rs` — original Club Finder expiration, supplied epoch offset, Gregorian arithmetic and exact microsecond conversion.

## Known gaps (current cycle)

- [ ] Native timezone source, DST behavior and unsupported argument handling remain evidence requests.

## Out of scope

- Real-time server synchronization, time-zone discovery, day/night state, and monthly adjustment. Existing calendar/reset inputs remain independent.
