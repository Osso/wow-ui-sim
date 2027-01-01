# Saved instance queries

- `GetNumSavedInstances()` counts host-supplied saved instance rows.
- VERIFIED (R88h308, Retail 70688 and Forever 70707): `GetSavedInstanceInfo(index)` returns name, unsigned low ID, reset, difficulty, locked, extended, unsigned high ID, map flag, size, difficulty name, total encounters, completed encounters, extension flag and signed map ID. A missing row returns `nil, 0, nil, 0, false, false, 0, false, 0, "", 0, 0, false, 0`. Non-numeric input raises `Usage: GetSavedInstanceInfo(index)`.
- `GetSavedInstanceChatLink(index)` returns the row's supplied link string,
  or nil for an out-of-range index.
- `GetSavedInstanceEncounterInfo(savedIndex, bossIndex)` returns
  (bossName, texture, defeated), or nils for an out-of-range row/boss.

VERIFIED Retail (r88h308follow answer:46): slot 9 = difficulty-detail selector 5 with map-fields selector `0x12` byte fallback; slots 11/12 = first/second outputs of `ReadSavedEncounterCounts(mapId, difficulty, encounterBits, 0, ...)`; slot 13 = difficulty selector-8 bit with `if (!policy && !entry.extended) flag = 1` forcing; slot 14 = signed `int32_t(entry.mapId)` from row `+0x00`. VERIFIED Retail: the map flag tests map type 2. The difficulty name comes from the difficulty catalog, or an empty string on a miss. VERIFIED Forever fixtures (answer:47): size was `0x89abcdef` with a nonzero detail value and `0x34` with a missing or zero detail. Its meaning as a player cap is UNKNOWN. Forever internals (policy globals/condition for slot 13, count method, slot-14 field identity) stay UNKNOWN (answer:48); the simulator uses the Retail predicate and Forever’s supplied difficulty catalog by inference. INFERRED: the simulator counts supplied encounters and defeated rows; native counting internals are UNKNOWN. Other profiles retain their prior tuple.

## World bosses and lock extensions (Retail and Forever)

VERIFIED (R88h311): `GetNumSavedWorldBosses` counts a separate list. `GetSavedWorldBossInfo(index)` truncates a numeric one-based index and returns the name (possibly empty), unsigned ID and signed reset. Missing rows, including zero, negative and overflowing indices, return `nil, 0, nil`. Invalid types raise a usage error.

VERIFIED (R88h311, r88h311 answer:115): `SetSavedInstanceExtend(index, extend)` accepts a numeric index and a boolean. Retail truncates a fractional index (numeric gate, truncation later); Forever uses an integer check whose fractional behavior is UNKNOWN. It updates local extension state and returns no values. Missing rows and the `0x10` record flag prevent the write. The simulator uses the supplied difficulty flags, not the policy-adjusted display flag. It does not send network requests or claim server settlement. The simulator truncates fractional extension indices on every profile; native Forever fractional behavior and exact error wording are UNKNOWN. The native setter can send when connected. Retail `RequestRaidInfo` requests a refresh without a local write; Forever behavior and native reply timing are UNKNOWN. INFERRED: `RequestRaidInfo` and `C_RaidLocks` use the same model on every client. See [simulated refresh](../admin-api/raid-locks.md).

## Raid information hover (Retail and Forever)

VERIFIED (R88h303, Retail 70688 and Forever 70707): `C_TooltipInfo.GetInstanceLockEncountersComplete(index)` reads one required index and uses the selected lockout record and its completion state. Native tooltip contents and miss arity remain UNKNOWN.

INFERRED from the separate `GameDialogDefs.lua` warning dialog: a populated saved instance with no defeated bosses shows `ALL_BOSSES_ALIVE`. If any boss is defeated, the type-15 tooltip shows `BOSSES`, then each supplied boss in order with red `BOSS_DEAD` or green `BOSS_ALIVE`. The simulator uses one-based indices and returns no values for missing rows or empty encounter input.

VERIFIED in `tests/tooltip_instance_lock.rs`: Retail and Forever populate visible saved-instance rows from host state on two routes. The classic test calls `ToggleRaidFrame()` and clicks `RaidFrameRaidInfoButton`. The Social UI test enables `socialUIEnabledClient` in its test environment, supplies raid-list availability on Forever, and calls `SocialUIControl.ToggleToTabAndSideWindow` for the Raid List tab and Raid Info side window. Both tests find the original scroll-box rows by index and invoke their bound `OnEnter` and `OnLeave` handlers. Neither tests row selection or the warning dialog.
