# Group loot roll deadline

`GetLootRollTimeLeft` feeds the original Group Loot timer (`Blizzard_UIPanels_Game/Mainline/GroupLootFrame.lua:421–435` in Camelot 70707). See [loot item hover](tooltip-loot-buyback.md) for the separate item lookup.

## What it must do

- [ ] Use each roll's own start time and `START_LOOT_ROLL` duration in milliseconds.
- [ ] Show elapsed simulation time in the original timer, including overlapping rolls with different start times and durations.
- [ ] Clamp the remaining time to zero. **INFERRED:** The deadline does not cancel or remove the roll; explicit roll completion still owns that transition (R88h141).
- [ ] Return one number, zero, for an unknown roll ID (**VERIFIED** native 70707 and 70688, R88h141). The simulator clamps an expired stored roll instead of copying the verified native unsigned wrap if a late record is still present.

## Tests asserting this spec

- `tests/forever_audit6_consumers.rs`: `group_loot_bars_track_independent_deadlines`.
