# Wrath Dungeon Finder and Raid Browser

## What it must do

The Wrath LFD and LFR panels list the simulator's dungeons and join or leave its one queue.

- [x] VERIFIED (FrameXML `LFGFrame.lua:15-28`): `GetLFDChoiceInfo` maps each dungeon ID to name, typeID, levels, expansion, group, texture, difficulty and maxPlayers.
- [x] VERIFIED (FrameXML `LFDFrame.lua:367-386`): `SetLFGDungeon`, `JoinLFG`, `ClearAllLFGDungeons`, `GetLFGInfoServer`, `GetLFGQueuedList` and `GetLFGQueueStats` work without a category.
- [x] VERIFIED (FrameXML `LFDFrame.lua:1204`, `LFDFrame.lua:1`): the list shows only rows with a header and an expansion up to Wrath.
- [x] VERIFIED (FrameXML `LFDFrame.lua`, `isRandomDungeonDisplayable`): the seeded random queue is a Wrath row, so the Type list offers it.
- [ ] VERIFIED (FrameXML `LFGFrame.lua:15-28`, `LFDFrame.lua:814`): `GetLFGDungeonInfo` gives the group ID as value 9 and no subtype.
- [x] INFERRED: `SetLFGComment` sets the comment that `GetLFGInfoServer` returns.

## Not modeled

- UNVERIFIED: the twelve Northrend rows (IDs, levels) in `default_lfd_dungeons` are fixtures, not client data.
- Raids for the Raid Browser: the seeds hold no Wrath raid.
- Other players' listings: a search finds nobody. The searched raid stays selected until `SearchLFGLeave`.
- Role check, boot vote, backfill, instance lock times, random dungeon reward items.

## Implementation inventory

- `src/lua_api/globals/real/wrath_legacy_lfg.rs`, `battlefield_lfg_probes/queue.rs`.
- `src/lua_api/state/defaults/lfg.rs`, `src/lua_api/workarounds/permanent/wrath_absent_services.rs` (raid browser).

## Tests asserting this spec

- `tests/wrath_social_frame.rs`.
