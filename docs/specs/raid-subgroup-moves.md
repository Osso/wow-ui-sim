# Raid subgroup changes

VERIFIED: Forever and Retail Mainline Raid UI use `SetRaidSubgroup` when a member is dropped on an empty subgroup and `SwapRaidSubgroup` when dropped on a member in a different subgroup.

## What it must do

- [ ] INFERRED: a leader or assistant can move a member to a subgroup with space, or exchange two members between subgroups. Group membership is unchanged and the original visible roster updates.
- [ ] INFERRED: invalid rows, invalid subgroups, full groups, and unauthorized moves do not change assignments.

## How it works

- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

- `src/c_api/raid_subgroups.rs`: shared subgroup mutation.
- `src/lua_api/globals/group_queries.rs`: roster read projection.
- `src/lua_api/game_data.rs`: member subgroup assignment.

## Tests asserting this spec

- `tests/forever_visible_ui_15.rs`: two empty subgroup moves and an occupied subgroup exchange through the original drag handlers.

## Known gaps (current cycle)

- [ ] UNKNOWN: native server acknowledgement, event order, invalid argument errors, and physical mouse drag.

## Out of scope

Native remote raid delivery.
