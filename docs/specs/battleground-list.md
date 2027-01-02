# Battleground list

`GetNumBattlegroundTypes`, `C_PvP.GetBattlegroundInfo` (Retail, PTR, Forever) and the global `GetBattlegroundInfo` (the other clients) read one list for each client.

## What it must do

- [ ] The list has the `BattlemasterList` rows with flag `0x10`, and no other test. VERIFIED in the native code of Retail, Forever and Mists; INFERRED for Wrath.
- [ ] Era and Anniversary: the rows whose first map is in the `Map` table (INFERRED). No 1.15.9 row has the flag, but `BattlefieldFrame.lua` reads `GetBattlegroundInfo`, so the rule or the flag is different there. This leaves out Battle for Blackrock (map 2777).
- [ ] The order is the minimum level, then the ID. Mists puts 32, 1082, 1083 and 1084 first. VERIFIED for Retail, Forever and Mists; INFERRED for the others.
- [ ] Mists and Wrath: `SortBGList()` takes and returns nothing. It uses the comparator of the list (VERIFIED for Retail and Forever; INFERRED for Mists and Wrath), so no row and no selected index moves. The vendor waits for no event: the next line reads the list (`Cata/PVPFrame.lua:591–592`, `PVPBattlegroundFrame.lua:244–246`). A list that a host supplies keeps the order of the host.
- [ ] Era and Anniversary do not have `SortBGList`: no loaded vendor file calls it, and the native rule is UNKNOWN.
- [ ] `C_PvP.GetBattlegroundInfo` takes an index from 1. Index 0 returns one `nil`, and a missing argument gives the usage error (VERIFIED). The index after the count returns one `nil` (INFERRED).

| Client | Rows |
|---|---|
| Retail, PTR | 15 |
| Forever | 3: Warsong Gulch, Arathi Basin, Darkspear Islands |
| Mists | 14, with the random row first and the outdoor zones Wintergrasp and Tol Barad |
| Wrath | 7, with the random row last |
| Era, Anniversary | 3: Warsong Gulch, Arathi Basin, Alterac Valley |

- [ ] `canEnter` is true when a `PVPDifficulty` bracket of the first `BattlemasterListXMap` map contains the player level. A map without brackets uses the level range of the row. Mists also tests the bounds of the row that are not zero.
- [ ] The specific list of the Retail PvP panel shows the rows that the player can enter: 13 at level 70, 15 at level 90.
- [ ] Mists: `C_PvP.GetWorldPVPAreaInfo` takes the index of this list, as the vendor panel does. A row with such a zone returns 1 as the last value of `GetBattlegroundInfo` (INFERRED).
- [ ] Mists, Era and Anniversary: `C_PvP.GetWorldPvPWaitTime(battleGroundID)` gives the start time of the outdoor zone with that ID and 0 for another battleground (INFERRED; the caller is `HonorFrameSpecificList_Update` of Mists).
- [ ] Only the classic clients have `GetWorldPVPAreaInfo`, `GetHolidayBGInfo`, `GetLocklistMap`, `GetLocklistMapName`, `SetLocklistMap` and `ClearLocklistMap` in `C_PvP`. No client has them as globals. VERIFIED in the wowless API dumps of Retail, PTR, Forever, Mists and Era; INFERRED for the others.
- [ ] Only Wrath has the globals `JoinBattlefield` and `RequestBattlefieldPositions`. The other clients join with `C_PvP.JoinBattlefield`. `RequestBattlefieldPositions` fires no event (INFERRED: the stock UI asks on every frame).
- [ ] The random Training Grounds queues are `C_PvP.JoinRandomTrainingGroundArena` and `C_PvP.JoinRandomTrainingGroundBG`; the button of `Blizzard_PVPUI.lua` calls both. The wins of the day are `HasRandomTrainingGroundArenaWinToday` and `HasRandomTrainingGroundBGWinToday`. VERIFIED names (wowless API dumps 12.1.7 and 1.60.1).
- [ ] The short and long descriptions come from the table. The battlemaster window of Era shows the long one.
- [ ] `isRandom` is true for row 32 (INFERRED).
- [ ] Forever does not have the global `GetBattlegroundInfo` (INFERRED: it is not in the native table of globals).

## Implementation inventory

- `tools/gen_battlegrounds.py` writes `crates/sim-data-profile/data/blizzard/battlegrounds_<client>.rs`: the listed rows in order, with the brackets. Each file names its build and the sha256 of its tables.
- `src/c_api/c_pvp/catalog.rs` has `PvpCatalog::battlegrounds`, the list; a host can replace it.
- `src/lua_api/globals/pvp_probes.rs` has the globals.

## Limits

- **Conditions are not evaluated.** The native code also evaluates the `PlayerCondition` of a row. Here only the level decides for these rows:
  - Forever: 2, 3 and 1157. The conditions are not in the `PlayerCondition` export.
  - Mists: 1, 2, 3, 30, 108, 120, 699, 708 and 754 test a server world state. The conditions of 1089 and 1116 are not in the export.
  - Wrath: 1, 2, 3 and 30 test a server world state.
  - Era and Anniversary: 1, 2 and 3 (not examined).
  - Retail and PTR: no row has a condition.
- Forever and Mists have one more native test, on runtime setting 10. Its meaning is UNKNOWN.
- UNKNOWN: rows that a hotfix changes.
- The Wrath build has no `BattlemasterListXMap` export; the map is `MapID_0` of the row.
- Era and Anniversary: the battlemaster window is not modeled. No loaded vendor file sets `BattlefieldFrame.selectedBG` or calls `GetNumBattlegroundTypes`; the window calls `GetBattlegroundInfo(nil)`. INFERRED: natively this gives the battleground of the open battlemaster. Here it gives nothing.
- `lfgDungeonID` and `mapDescription` have no source and stay empty.
- Training Grounds stay disabled, without rows.
- `C_PvP.GetRandomBGInfo`, `GetRandomEpicBGInfo` and, on the classic clients, `GetHolidayBGInfo` do not read this list. Except on Forever, they keep their example values.

## Tests

`tests/pvp_info.rs`, `tests/p1200_rest_catalogs.rs`, `tests/battlefield_lfg_probes.rs`, `tests/blizzard_pvp_state_consumers.rs`, `tests/mists_pvp_ui_panel.rs`, `tests/classic_chat_mail_pvp.rs`, `tests/wrath_social_frame.rs`.
