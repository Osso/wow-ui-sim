# Raid subgroup changes

VERIFIED: selected Forever `Blizzard_RaidUI.toc:2,5–7` and Retail `Blizzard_RaidUI_Mainline.toc:2–6` select Mainline Raid UI. Their `Mainline/Blizzard_RaidUI.lua:601,607` and `600,606` call `SwapRaidSubgroup` and `SetRaidSubgroup`, respectively. Neither legacy name occurs in either pinned generated documentation inventory. Forever `Blizzard_FrameXMLBase/Shared/Constants.lua:2–3` defines eight subgroups with five members each. The `Blizzard_RaidUI` of Wrath, Mists, Era and Anniversary calls both functions too, so every client has them.

## What it must do

- [ ] INFERRED: a leader or assistant can move a member to a subgroup with space, or exchange two members between subgroups. Group membership is unchanged and the original visible roster updates.
- [ ] INFERRED: invalid rows, invalid subgroups, full groups, and unauthorized moves do not change assignments.

## How it works

- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

- `crates/sim-social/src/c_api/raid_subgroups.rs`: shared subgroup mutation.
- `src/lua_api/globals/group_queries.rs`: roster read projection.
- `src/lua_api/game_data.rs`: member subgroup assignment.

## Tests asserting this spec

- `tests/forever_visible_ui_15.rs`: two empty subgroup moves and an occupied subgroup exchange through the original drag handlers.

## Known gaps (current cycle)

- [ ] UNKNOWN: native server acknowledgement, event order, invalid argument errors, and physical mouse drag.

## Out of scope

Native remote raid delivery.
