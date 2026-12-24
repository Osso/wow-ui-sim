# Vanilla group-finder catalog

The group finder of Era, Anniversary and Forever shows the dungeons, raids, zones and battlegrounds of the original game.

## What it must do

- [ ] Era uses the 98 activities, five categories and five groups of the 1.15.9.71313 exports. Forever uses its 1.60.1.70707 exports.
- [ ] INFERRED: Anniversary uses the Era rows. No Anniversary export is in the repository.
- [ ] The levels are those of the client table. Four Era activities have a suggested maximum above the level cap of 60: Eastern Plaguelands (870) and Winterspring (890) 63, Warsong Gulch (924) and Arathi Basin (930) 69. The level cap applies only to invented values, such as characters and example quests.
- [ ] `GetLFGDungeonInfo` gives the names, IDs and types of the client table `LFGDungeons`: 67 rows on Era and Anniversary, 71 on Forever. There is no random queue, raid finder or follower dungeon.
- [ ] The dungeon levels of Era are those of its table. The Forever table has none: the 67 shared IDs use the Era levels (INFERRED), and 3271 to 3274 give 0 (unknown).
- [ ] The table gives no group size or texture, so these values are 0 and empty. The recommended level is the maximum level (INFERRED).
- [ ] `GetNumBattlegroundTypes` and `GetBattlegroundInfo` of Era and Anniversary list Alterac Valley, Warsong Gulch and Arathi Basin, the battleground rows of `LFGDungeons`. The order by battleground ID is INFERRED. The Vanilla world has no outdoor PvP zone with a queue and no random, holiday or epic queue, so `C_PvP.GetWorldPVPAreaInfo`, `GetRandomBGInfo`, `GetHolidayBGInfo` and `GetRandomEpicBGInfo` return nothing (INFERRED).
- [ ] Forever: the battleground functions use `BattlemasterList` of 1.60.1.70707. `GetNumBattlegroundTypes` and `GetBattlegroundInfo` list the four rows whose map is in its `Map` table: Alterac Valley, Warsong Gulch, Arathi Basin and Darkspear Islands. `GetRandomBGInfo` is row 32 and `GetRandomEpicBGInfo` row 901, both for levels 10 to 60. INFERRED: the epic queue is closed, because it has no map. There is no outdoor PvP zone; the current holiday battleground is unknown, so `GetHolidayBGInfo` returns nothing.
- [ ] The example listings name activities that are in both catalogs. The listings are authored (INFERRED), not client data.

## Implementation inventory

- `tools/gen_lfg_catalog.py` writes `src/lua_api/state/defaults/lfg/{era,forever}.rs` from `data/db2/era-1.15.9.71313` and `data/db2/wowforever-1.60.1.70707`.
- `src/lua_api/state/defaults/lfg/catalog.rs` selects the catalog and builds the rows.
- `src/lua_api/state_defaults.rs` has the example listings.

## Limits

- No Era, Anniversary or Forever TOC loads the Dungeon Finder panel. A player sees the dungeon rows only in the queue status with an active queue; addons can read them.
- Source of the Forever battlegrounds: `https://wago.tools/db2/BattlemasterList/csv?build=1.60.1.70707` (sha256 `83125406d2c17ec1ac7c03a7d6bc3ed2b2ab590716740454b1b7bb471db5215d`) and `BattlemasterListXMap` (sha256 `41acd1f7a4e77c14d36137364ea25a18ece4e675c25d7c2543cecd823945adf6`). Left out: Battle for Blackrock (map 2777 is not in `Map`), Battle for Gilneas (no map and no level range) and Mak'gora Arena (an arena).
- UNKNOWN: whether the native Forever list also counts the two random rows or the rows left out, and the conditions to enter: the condition IDs of the rows are not in the `PlayerCondition` export.
- `C_PvP.GetBattlegroundInfo` reads a separate list that is empty until a host supplies it, on Retail and Forever.
- No Forever TOC loads `Blizzard_PVPUI` (`ExcludeLoadGameType: camelot`), so only addons read these values there.
- Whether `GetLFDChoiceOrder` natively lists zone and battleground rows is unknown. It lists each row here.

## Tests

`tests/pvp_info.rs`, `tests/battlefield_lfg_probes.rs`, `tests/lfd_globals.rs`, `tests/lfd_random_globals.rs`, `tests/lfg_categories.rs`, `tests/test_premade_groups.rs`, `tests/c_lfg_info_probes.rs`, `tests/classic_group_finder_panel.rs`.
