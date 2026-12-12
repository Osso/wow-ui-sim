# Saved instance queries

- `GetNumSavedInstances()` counts host-supplied saved instance rows.
- `GetSavedInstanceInfo(index)` returns (name, "", resetOffset, difficulty,
  locked, extended, instanceID2, chatLink, nil...) — 14 values with a fixed empty second field and six trailing nils. A missing row returns 14 nils.
- `GetSavedInstanceChatLink(index)` returns the row's supplied link string,
  or nil for an out-of-range index.
- `GetSavedInstanceEncounterInfo(savedIndex, bossIndex)` returns
  (bossName, texture, defeated), or nils for an out-of-range row/boss.

The host supplies the saved rows. Native defaults
for unsupplied rows are nil-based (INFERRED).

## Raid information hover (Retail and Forever)

VERIFIED (R88h303, Retail 70688 and Forever 70707): `C_TooltipInfo.GetInstanceLockEncountersComplete(index)` reads one required index and uses the selected lockout record and its completion state. Native tooltip contents and miss arity remain UNKNOWN.

INFERRED from the separate `GameDialogDefs.lua` warning dialog: a populated saved instance with no defeated bosses shows `ALL_BOSSES_ALIVE`. If any boss is defeated, the type-15 tooltip shows `BOSSES`, then each supplied boss in order with red `BOSS_DEAD` or green `BOSS_ALIVE`. The simulator uses one-based indices and returns no values for missing rows or empty encounter input.

The intended test route in `tests/tooltip_instance_lock.rs` seeds saved instance rows in host state, opens the Raid panel with `ToggleRaidFrame()`, and clicks the original `RaidFrameRaidInfoButton`. The test looks up the visible saved instance rows by index in `RaidInfoFrame.ScrollBox` and calls each row's `OnEnter` and `OnLeave` handlers directly. It does not supply its own row buttons or element data, test row selection, or go through the Social UI or the warning dialog.
