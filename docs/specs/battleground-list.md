# Battleground list of Retail, PTR and Forever

`GetNumBattlegroundTypes` and `C_PvP.GetBattlegroundInfo` read one list.

## What it must do

- [ ] The count of `GetNumBattlegroundTypes` is the number of rows that `C_PvP.GetBattlegroundInfo` returns. The next index returns `nil`.
- [ ] Retail and PTR: 15 rows of `BattlemasterList`, those with flag 16. INFERRED: the flag means "listed as a battleground"; it leaves out brawls, rated, test and training rows and the old Warsong Gulch and Arathi Basin.
- [ ] Forever: the four rows whose map is in its `Map` table. Flag 16 is not set on Alterac Valley there, so the flag rule would give three rows.
- [ ] `canEnter` is true when the player level is in the level range of the row (INFERRED).
- [ ] The specific list of the Retail PvP panel shows the rows that the player can enter: 13 at level 70, 15 at level 90.
- [ ] Forever does not have the global `GetBattlegroundInfo`. It is not in the captured list of that client.

## Implementation inventory

- `src/c_api/c_pvp/battleground_rows.rs` — the rows.
- `src/c_api/c_pvp/catalog.rs` — `PvpCatalog::battlegrounds`, the list; a host can replace it.
- `src/lua_api/globals/pvp_probes.rs` — `GetNumBattlegroundTypes`, and the older global for the other clients.

## Limits

- Source: `https://wago.tools/db2/BattlemasterList/csv?build=12.1.5.70783` (sha256 `a2b75a601fc64d1fcb73402772ab4b2258e7bac875b789e235ff033985e73677`) and `BattlemasterListXMap` (sha256 `37933dd02d8c691a7b86bd415be1537e09e2d3274d69bfc17b8a684ec0a8262a`). The exports of 12.1.7.70493 are equal. Forever: see [Vanilla group-finder catalog](vanilla-lfg-catalog.md).
- UNKNOWN: the native order (here by ID), and whether the native list also has the random rows 32 and 901.
- `lfgDungeonID` and `mapDescription` have no source and stay empty. The descriptions are empty in the Retail table; the Forever table has some, which are not used.
- Training Grounds stay disabled, without rows.
- `C_PvP.GetRandomBGInfo`, `GetRandomEpicBGInfo` and `GetHolidayBGInfo` of Retail and PTR keep their example values.

## Tests

`tests/pvp_info.rs`, `tests/p1200_rest_catalogs.rs`, `tests/battlefield_lfg_probes.rs`, `tests/blizzard_pvp_state_consumers.rs`.
