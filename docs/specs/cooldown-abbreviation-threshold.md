# Cooldown abbreviation threshold

`Cooldown:SetCountdownAbbrevThreshold` configures seconds-based countdown abbreviation; `SetMinimumCountdownDuration` and its getter use milliseconds. Public methods live in `src/lua_api/frame/methods/widgets/cooldown.rs`; countdown text is consumed in `src/iced_app/quad_builders_cooldown.rs`. See [rendering pipeline](../rendering-pipeline.md) and [attached formatters](cooldown-countdown-formatter.md).

## What it must do

### Text without a formatter

VERIFIED for Retail, PTR, Forever and Mists (clean-room answer 650), INFERRED for Era. T is the abbreviation threshold, 120 seconds by default.

- [ ] The time is rounded up to whole seconds first. From 60 seconds and below T the text is `m:ss`, when T is below 3600: 59.5 gives `1:00`, 119 gives `1:59`.
- [ ] Else the text has one unit, rounded up: `45`, `2m`, `5h`, `3d`. With the default T, 119.5 gives `2m` and 121 gives `3m`; 3541 seconds are 60 minutes and give `1h`.
- [ ] `SetUseAuraDisplayTime(true)`: nothing is rounded up. 119.9 gives `1:59`, 150 gives `2m`, 0.9 gives `0`.
- [ ] Below the [decimal threshold](cooldown-decimal-threshold.md) the time is not rounded, and has one decimal unless it is `m:ss`.
- [ ] The setter has no range check; the client keeps the low 32 bits of the whole milliseconds. A change takes effect at once.
- [ ] A custom formatter replaces this text; without it the current thresholds apply. The gates for hidden numbers, minimum duration and the end remain.
- [ ] The texts are the global strings `COOLDOWN_DURATION_SEC`, `_MIN`, `_HOURS`, `_DAYS`, `_MIN_SEC` and `_TEN_SEC` of the client.

### Minimum duration — existing policy controls

- [ ] Preserve fractional milliseconds (91000.5, 90999.5), fractional abbreviation seconds (91.25), and independence from `SetCountdownMillisecondsThreshold(3.25)` in public getter round-trips.
- [ ] Gate against the total duration in milliseconds, not remaining time: total 91 seconds is eligible with minimum 90999.5 ms, suppressed with 91000 or 91000.5 ms.
- [ ] The total must be greater than the minimum ([rule and labels](toy-cooldown-visibility.md)).
- [ ] Eligibility persists while remaining time ticks below the minimum; an ineligible total stays suppressed across ticks. Changing minimum re-evaluates eligibility; expiry still suppresses output.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)
- [Countdown formatter contract](cooldown-countdown-formatter.md)
- [Cooldown numeric methods](cooldown-numeric-methods.md)

## Implementation inventory

- `src/lua_api/frame/methods/widgets/cooldown.rs` — public setters/getters with explicit storage units.
- `crates/sim-base/src/widget/frame.rs` — remaining-time calculation and total-duration minimum gate.
- `src/iced_app/quad_builders_cooldown.rs` — countdown text selection.

## Tests asserting this spec

- `crates/sim-gui/src/iced_app/quad_builders_cooldown.rs` — `countdown_text_changes_its_unit_and_its_rounding_with_the_time`; `countdown_formatter_tests.rs` beside it has the threshold changes, the minimum duration and the formatters.
- `tests/cooldown_widget.rs` — `cooldown_threshold_storage_preserves_fractional_units_and_independence`, inside the existing grouped `integration` target. No new Cargo targets.
