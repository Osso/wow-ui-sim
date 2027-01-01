# Wrath Dungeon Finder and Raid Browser

## What it must do

The Wrath LFD and LFR panels list the simulator's dungeons and join or leave its one queue.

- [x] VERIFIED (FrameXML `LFGFrame.lua:15-28`): `GetLFDChoiceInfo` maps each dungeon ID to name, typeID, levels, expansion, group, texture, difficulty and maxPlayers.
- [x] VERIFIED (FrameXML `LFDFrame.lua:367-386`): `SetLFGDungeon`, `JoinLFG`, `ClearAllLFGDungeons`, `GetLFGInfoServer`, `GetLFGQueuedList` and `GetLFGQueueStats` work without a category.
- [x] VERIFIED (FrameXML `LFDFrame.lua:1204`, `LFDFrame.lua:1`): the list shows only rows with a header and an expansion up to Wrath.
- [x] VERIFIED (FrameXML `LFDFrame.lua`, `isRandomDungeonDisplayable`): the seeded random queue is a Wrath row, so the Type list offers it.
- [ ] VERIFIED (FrameXML `LFGFrame.lua:15-28`, `LFDFrame.lua:814`): `GetLFGDungeonInfo` gives the group ID as value 9 and no subtype.
- [x] VERIFIED (FrameXML `LFRFrame.lua:485-690`): the Raid Browser shows the players of `A_Admin.SetRaidBrowserListings(json)` for the searched raid. Without it a search finds only the player. The searched raid stays selected until `SearchLFGLeave`.
- [x] INFERRED: `JoinLFG` with raids lists the player (`GetLFGMode` "listed") and starts no queue.
- [x] INFERRED: `SetLFGComment` sets the comment that `GetLFGInfoServer` returns.

## Not modeled

- UNVERIFIED: the twelve Northrend rows (IDs, levels) in `default_lfd_dungeons` are fixtures, not client data.
- Role check, boot vote, backfill, instance lock times, random dungeon reward items.

## Implementation inventory

- `crates/sim-social/src/lua_api/globals/real/wrath_legacy_lfg.rs`, `battlefield_lfg_probes/queue.rs`.
- `crates/sim-base/src/lua_api/state/defaults/lfg.rs`, `src/lua_api/globals/real/wrath_raid_browser.rs`.

## Tests asserting this spec

- `tests/wrath_social_frame.rs`, `tests/wrath_host_lists.rs`.
