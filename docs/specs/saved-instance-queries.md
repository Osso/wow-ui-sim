# Saved instance queries

- `GetNumSavedInstances()` counts host-supplied saved instance rows.
- VERIFIED (R88h308, Retail 70688 and Forever 70707): `GetSavedInstanceInfo(index)` returns name, unsigned low ID, reset, difficulty, locked, extended, unsigned high ID, map flag, size, difficulty name, total encounters, completed encounters, extension flag and signed map ID. A missing row returns `nil, 0, nil, 0, false, false, 0, false, 0, "", 0, 0, false, 0`. Non-numeric input raises `Usage: GetSavedInstanceInfo(index)`.
- `GetSavedInstanceChatLink(index)` returns the row's supplied link string,
  or nil for an out-of-range index.
- `GetSavedInstanceEncounterInfo(savedIndex, bossIndex)` returns
  (bossName, texture, defeated), or nils for an out-of-range row/boss.

VERIFIED Retail: the map flag tests map type 2. Nonzero difficulty size takes precedence over the map size byte. Difficulty flag bit 4 sets the extension flag; a disabled policy also sets it on unextended rows. The difficulty name comes from the difficulty catalog, or an empty string on a miss. VERIFIED Forever fixtures: size was `0x89abcdef` with a nonzero detail value and `0x34` with a missing or zero detail. Its meaning as a player cap is UNKNOWN. Forever's native extension predicate is UNKNOWN; the simulator uses the Retail predicate and Forever’s supplied difficulty catalog by inference. VERIFIED Retail: a helper receives map ID, difficulty and encounter bits and produces both counts. INFERRED: the simulator counts supplied encounters and defeated rows; native counting internals are UNKNOWN. Other profiles retain their prior tuple.

## Raid information hover (Retail and Forever)

VERIFIED (R88h303, Retail 70688 and Forever 70707): `C_TooltipInfo.GetInstanceLockEncountersComplete(index)` reads one required index and uses the selected lockout record and its completion state. Native tooltip contents and miss arity remain UNKNOWN.

INFERRED from the separate `GameDialogDefs.lua` warning dialog: a populated saved instance with no defeated bosses shows `ALL_BOSSES_ALIVE`. If any boss is defeated, the type-15 tooltip shows `BOSSES`, then each supplied boss in order with red `BOSS_DEAD` or green `BOSS_ALIVE`. The simulator uses one-based indices and returns no values for missing rows or empty encounter input.

VERIFIED in `tests/tooltip_instance_lock.rs`: Retail and Forever populate visible saved-instance rows from host state on two routes. The classic test calls `ToggleRaidFrame()` and clicks `RaidFrameRaidInfoButton`. The Social UI test enables `socialUIEnabledClient` in its test environment, supplies raid-list availability on Forever, and calls `SocialUIControl.ToggleToTabAndSideWindow` for the Raid List tab and Raid Info side window. Both tests find the original scroll-box rows by index and invoke their bound `OnEnter` and `OnLeave` handlers. Neither tests row selection or the warning dialog.
