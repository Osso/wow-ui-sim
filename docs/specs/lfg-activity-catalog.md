# Group-finder activity catalog

The group finder shows the activities of the client, with their client names. The group finder of Era, Anniversary and Forever shows the dungeons, raids, zones and battlegrounds of the original game. The finder of Mists shows those up to Pandaria, the finder of Wrath those up to Northrend.

## What it must do

- [ ] Retail and PTR use the 1113 activities, ten categories and 234 groups of the 12.1.5.70783 exports. The rows of PTR 12.1.7.70493 are the same.
- [ ] Wrath uses the 285 activities, five categories and their groups of the 3.4.3.54261 exports.
- [ ] A row whose condition is world state 3785 is content that is removed from the game, such as Torghast and Island Expeditions. It is left out (INFERRED). Of rows that show the same, only the first is kept (INFERRED).
- [ ] An activity is available when the player has the level of its condition. An activity of Remix is available only in an active Remix season. A keystone activity is available when its dungeon is in the display season (`MythicPlusSeasonTrackedMap`) (INFERRED).
- [ ] `GetAvailableCategories`, `GetAvailableActivityGroups`, `GetAvailableActivities` and a search give only what is available and has every requested filter bit (INFERRED from the stock calls with several bits).
- [ ] `CurrentSeason` is set on all difficulties of a dungeon whose keystone is in the season, `CurrentExpansion` on the activities of the newest expansion (INFERRED). `GetActivityInfoTable().filters` has neither (INFERRED).
- [ ] The meaning of the flag bits of `GroupFinderActivity` and `GroupFinderCategory` is INFERRED from the rows that have them.
- [ ] `GetActivityInfoTable` gives the kind of an activity: PvP, rated PvP, raid of the newest expansion, Mythic+, Normal, Heroic, Mythic; and its map and difficulty (INFERRED from category, difficulty and keystone dungeon).
- [ ] The title of a listing for the own keystone has the name of the dungeon and the level (INFERRED).
- [ ] Era uses the 98 activities, five categories and five groups of the 1.15.9.70003 exports. Forever uses its 1.60.1.70707 exports.
- [ ] INFERRED: Anniversary uses the Era rows. No Anniversary export is in the repository.
- [ ] The levels are those of the client table. Four Era activities have a suggested maximum above the level cap of 60: Eastern Plaguelands (870) and Winterspring (890) 63, Warsong Gulch (924) and Arathi Basin (930) 69. The level cap applies only to invented values, such as characters and example quests.
- [ ] `GetLFGDungeonInfo` gives the names, IDs and types of the client table `LFGDungeons`: 67 rows on Era and Anniversary, 71 on Forever. There is no random queue, raid finder or follower dungeon.
- [ ] The dungeon levels of Era are those of its table. The Forever table has none: the 67 shared IDs use the Era levels (INFERRED), and 3271 to 3274 give 0 (unknown).
- [ ] The table of the Vanilla clients gives no group size and no background, so these values are 0 and nil. The recommended level is the maximum level (INFERRED).
- [ ] Mists uses the 415 activities, nine categories and 40 groups of the 5.5.4.70268 exports, and the rows of `LFGDungeons` and `LFGDungeonGroup`. INFERRED: a row with minimum level 99 is closed and left out.
- [ ] Mists: the dungeon list (`GetLFDChoiceOrder`) has each header of `LFGDungeonGroup` with its dungeons in the order of the table. Random queues, raid finder wings, raids, scenarios and flexible raids are not in it.
- [ ] Mists: `GetNumRandomDungeons` counts the random dungeon queues, not the random scenarios. `GetNumRFDungeons` counts the raid finder wings, not the flexible raids. The best random queue is the latest one that admits the level of the player (INFERRED).
- [ ] Mists: `IsLFGDungeonJoinable` hides a queue that does not admit the level of the player (INFERRED). Retail, PTR and Wrath do the same. The Vanilla clients keep it visible.
- [ ] Mists: a heroic dungeon has the subtype `LFG_SUBTYPEID_HEROIC`; the table has one subtype for all dungeons, so the subtypes after it are one higher (INFERRED from `Constants.lua`).
- [ ] Retail uses the rows of `LFGDungeons` and `LFGDungeonGroup` 12.1.5.70783, with the levels of `ContentTuning` (the finder levels first, INFERRED) and the names of `Map`. PTR replaces one row and adds 12 rows of 12.1.7.70493. Wrath uses the rows of 3.4.3.54261. No client has an invented dungeon.
- [ ] Retail lists a dungeon below its header when it has bit 0x40 of `Flags_0`, the normal, heroic or follower difficulty, and levels that meet those of its random queue (INFERRED). Every other row stays readable through `GetLFGDungeonInfo`.
- [ ] A season queue and its dungeons are open only in their display season. The season of a group is the one with the same maps in `MythicPlusSeasonTrackedMap`. While the heroic queue of a season is open, the plain heroic dungeons of the same expansion are closed (INFERRED).
- [ ] A Remix row is open only in an active Remix season (INFERRED: the Timerunning groups, and the rows with the condition of a Timerunning queue).
- [ ] The rows of World Events and Timewalking are closed on all clients, because no event runs (INFERRED). On Retail, a raid that is not a Raid Finder wing for the present levels is closed, and a scenario outside Remix (INFERRED). The Scenario Finder lists only the scenarios that are not closed.
- [ ] The best random queue is the open one of the newest expansion, then the one with the highest minimum level, then the highest difficulty; of equal queues the first (INFERRED). The best raid wing is the first open one. The example rewards of Retail belong to the best queue.
- [ ] `GetLFGDungeonInfo` gives the background as the file ID of the table. Without a picture it gives nil, and the stock UI brings its own. A normal random queue without a picture has the parchment (INFERRED).
- [ ] Wrath: a heroic dungeon and its header have type 5, a raid and its header type 2. The Raid Browser lists the raids below their headers; the dungeon list does not.
- [ ] The [battleground list](battleground-list.md) of Era and Anniversary has three rows. The Vanilla world has no outdoor PvP zone with a queue and no random, holiday or epic queue, so `C_PvP.GetWorldPVPAreaInfo`, `GetRandomBGInfo`, `GetHolidayBGInfo` and `GetRandomEpicBGInfo` return nothing (INFERRED).
- [ ] Forever: the [battleground list](battleground-list.md) has three rows. `GetRandomBGInfo` is row 32 of `BattlemasterList` 1.60.1.70707 and `GetRandomEpicBGInfo` row 901, both for levels 10 to 60. INFERRED: the epic queue is closed, because it has no map. Forever has no `GetWorldPVPAreaInfo` and no `GetHolidayBGInfo` (wowless API dump).
- [ ] The example listings name activities of the catalog of the client. The listings are authored (INFERRED), not client data.

## Implementation inventory

- `tools/gen_lfg_catalog.py` writes `crates/sim-base/src/lua_api/state/defaults/lfg/{retail,wrath,mists,era,forever}.rs` from the exports in `data/blizzard/db2`. `--sources DIR` first writes the parts of large tables: `GroupFinderCondition.csv` (`PlayerCondition` and `ContentTuning` of the activities), `LFGDungeonDetail.csv` (levels and map names of the dungeons) and the PTR rows of `LFGDungeons.csv` that differ from Retail.
- `crates/sim-base/src/lua_api/state/defaults/lfg/catalog.rs` selects the catalog and builds the rows. `crates/sim-base/src/lua_api/state/lfg_availability.rs` selects the available activities, dungeons and queues.
- `crates/sim-social/src/lua_api/globals/battlefield_lfg_probes.rs` gives each finder its rows.
- `crates/sim-base/src/lua_api/state_defaults.rs` has the example listings.

## Limits

- 185 Retail rows name one of 42 conditions that the client table does not have. No stock Lua file gives a rule for them, so they are available:
  - Torghast, 119 rows: 85370 to 85374, 85376, 85391, 88259 to 88261, 96523;
  - battlegrounds and arena skirmishes, 21 rows: 86425 to 86431, one for each level bracket;
  - Iron Docks and Grimrail Depot, 15 rows: 87337;
  - Legion raids, 26 rows: 38619, 38620, 38631, 38632, 47235, 48503 to 48505, 51653, 51656, 149622 to 149631;
  - Tazavesh, 3 rows: 139943, 139944;
  - Island Expeditions, 1 row: 85363.
- The dungeons that a random queue can give (`Random_ID`) are not modeled.
- Mists: the scenario finder stays empty, because two factions have rows of their own and the rows do not yet name the faction.
- No Era, Anniversary or Forever TOC loads the Dungeon Finder panel. A player sees the dungeon rows only in the queue status with an active queue; addons can read them.
- No Forever TOC loads `Blizzard_PVPUI` (`ExcludeLoadGameType: camelot`), so only addons read these values there.
- Whether `GetLFDChoiceOrder` natively lists zone and battleground rows is unknown. It lists each row here.

## Tests

`tests/pvp_info.rs`, `tests/battlefield_lfg_probes.rs`, `tests/lfd_globals.rs`, `tests/lfd_random_globals.rs`, `tests/lfg_categories.rs`, `tests/test_premade_groups.rs`, `tests/c_lfg_info_probes.rs`, `tests/classic_group_finder_panel.rs`.
