# GetQuestResetTime

Status: implemented simulator model over the modeled daily reset.
Authority: secure-publication CSV (`_G.GetQuestResetTime`, Game context,
VERIFIED registration) plus the `C_DateAndTime` daily-reset model
(INFERRED, R88df). No decomp answer covers this global's source.

## What it must do

- [x] `GetQuestResetTime()` publishes one number: seconds until the next
      daily reset under the supplied reset schedule.
- [x] The value tracks `C_DateAndTime.GetSecondsUntilDailyReset()` exactly,
      including `A_Admin.SetWeeklyResetSchedule` changes (INFERRED source
      identity: both read the one modeled daily reset).
- [x] Publication: Retail and Forever register the Rust global from
      `src/lua_api/globals/real/game_clock.rs`. Other profiles keep the
      temporary Lua fallback in `game_time_calendar_invites.rs`, which
      delegates to the same modeled reset when present.

## Evidence labels

- Registration on Retail: VERIFIED (secure-publication CSV 12.1.5.70688).
- Forever registration: INFERRED (no pinned declaration file names it;
  the Forever `api_surface` missing list does not contain it, so it was
  never a listed Forever gap).
- Daily-reset source identity: INFERRED. Native producer UNKNOWN; a
  batched decomp question is pending (keep-models-85 Q3).
- Value when no reset is scheduled: UNKNOWN. The model always computes a
  next reset from the supplied civil time and reset hour, so the result
  is a positive second count in (0, 86400].

## Implementation inventory

- `src/c_api/c_date_and_time.rs` — `seconds_until_daily_reset_from_state`
  (shared computation).
- `src/lua_api/globals/real/game_clock.rs` — `get_quest_reset_time`,
  registered on Retail/Forever.
- `src/lua_api/workarounds/temporary/game_time_calendar_invites.rs` —
  Lua fallback retained only outside Retail/Forever.

## Tests asserting this spec

`tests/keep_models_85.rs`: `get_quest_reset_time_matches_modeled_daily_reset`
— Rust producer, tracks the daily model, follows the admin schedule
(68400 s at the default noon/07:00, 43200 s at reset hour 0).
