# Classic group-finder catalog

The group finder of Era, Anniversary and Forever shows the dungeons, raids, zones and battlegrounds of the original game. The finder of Mists shows those up to Pandaria.

## What it must do

- [ ] Era uses the 98 activities, five categories and five groups of the 1.15.9.70003 exports. Forever uses its 1.60.1.70707 exports.
- [ ] INFERRED: Anniversary uses the Era rows. No Anniversary export is in the repository.
- [ ] The levels are those of the client table. Four Era activities have a suggested maximum above the level cap of 60: Eastern Plaguelands (870) and Winterspring (890) 63, Warsong Gulch (924) and Arathi Basin (930) 69. The level cap applies only to invented values, such as characters and example quests.
- [ ] `GetLFGDungeonInfo` gives the names, IDs and types of the client table `LFGDungeons`: 67 rows on Era and Anniversary, 71 on Forever. There is no random queue, raid finder or follower dungeon.
- [ ] The dungeon levels of Era are those of its table. The Forever table has none: the 67 shared IDs use the Era levels (INFERRED), and 3271 to 3274 give 0 (unknown).
- [ ] The table gives no group size or texture, so these values are 0 and empty. The recommended level is the maximum level (INFERRED).
- [ ] Mists uses the 417 activities, nine categories and 40 groups of the 5.5.4.70268 exports, and the rows of `LFGDungeons` and `LFGDungeonGroup`. INFERRED: a row with minimum level 99 is closed and left out.
- [ ] Mists: the dungeon list (`GetLFDChoiceOrder`) has each header of `LFGDungeonGroup` with its dungeons in the order of the table. Random queues, raid finder wings, raids, scenarios and flexible raids are not in it.
- [ ] Mists: `GetNumRandomDungeons` counts the random dungeon queues, not the random scenarios. `GetNumRFDungeons` counts the raid finder wings, not the flexible raids. The best random queue is the latest one that admits the level of the player (INFERRED).
- [ ] Mists: `IsLFGDungeonJoinable` hides a queue that does not admit the level of the player (INFERRED). The other clients keep it visible.
- [ ] Mists: a heroic dungeon has the subtype `LFG_SUBTYPEID_HEROIC`; the table has one subtype for all dungeons, so the subtypes after it are one higher (INFERRED from `Constants.lua`).
- [ ] The [battleground list](battleground-list.md) of Era and Anniversary has three rows. The Vanilla world has no outdoor PvP zone with a queue and no random, holiday or epic queue, so `C_PvP.GetWorldPVPAreaInfo`, `GetRandomBGInfo`, `GetHolidayBGInfo` and `GetRandomEpicBGInfo` return nothing (INFERRED).
- [ ] Forever: the [battleground list](battleground-list.md) has three rows. `GetRandomBGInfo` is row 32 of `BattlemasterList` 1.60.1.70707 and `GetRandomEpicBGInfo` row 901, both for levels 10 to 60. INFERRED: the epic queue is closed, because it has no map. Forever has no `GetWorldPVPAreaInfo` and no `GetHolidayBGInfo` (wowless API dump).
- [ ] The example listings name activities that are in both catalogs. The listings are authored (INFERRED), not client data.

## Implementation inventory

- `tools/gen_lfg_catalog.py` writes `src/lua_api/state/defaults/lfg/{era,forever,mists}.rs` from `data/db2/era-1.15.9.70003`, `data/db2/wowforever-1.60.1.70707` and `data/db2/mists-5.5.4.70268`.
- `src/lua_api/state/defaults/lfg/catalog.rs` selects the catalog and builds the rows.
- `src/lua_api/globals/battlefield_lfg_probes.rs` gives each finder its rows.
- `src/lua_api/state_defaults.rs` has the example listings.

## Limits

- Mists: the scenario finder stays empty, because two factions have rows of their own and the rows do not yet name the faction. The rows give no background picture.
- No Era, Anniversary or Forever TOC loads the Dungeon Finder panel. A player sees the dungeon rows only in the queue status with an active queue; addons can read them.
- No Forever TOC loads `Blizzard_PVPUI` (`ExcludeLoadGameType: camelot`), so only addons read these values there.
- Whether `GetLFDChoiceOrder` natively lists zone and battleground rows is unknown. It lists each row here.

## Tests

`tests/pvp_info.rs`, `tests/battlefield_lfg_probes.rs`, `tests/lfd_globals.rs`, `tests/lfd_random_globals.rs`, `tests/lfg_categories.rs`, `tests/test_premade_groups.rs`, `tests/c_lfg_info_probes.rs`, `tests/classic_group_finder_panel.rs`.
