# Saved instance queries

- `GetNumSavedInstances()` counts host-supplied saved instance rows.
- `GetSavedInstanceInfo(index)` returns (name, "", resetOffset, difficulty,
  locked, extended, instanceID2, chatLink, nil...) — 14 values, nil-filled
  past the link when no row exists.
- `GetSavedInstanceChatLink(index)` returns the row's supplied link string,
  or nil for an out-of-range index.
- `GetSavedInstanceEncounterInfo(savedIndex, bossIndex)` returns
  (bossName, texture, defeated), or nils for an out-of-range row/boss.

All values come from host-supplied rows; nothing is invented. Native defaults
for unsupplied rows are nil-based (INFERRED).
