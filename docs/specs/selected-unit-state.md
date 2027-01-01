# State of the selected units

`target` and `focus` name a unit. When this unit is the player or a member of the active group, its values have one place: the player or the member. See [Lua API architecture](../lua-api.md).

## What it must do

- [x] Each query of `target` or `focus` reads the current values of the selected player or member: health, power, death, connection, auras, group membership, macro conditions, the target check of a cast.
- [x] `SetTargetHealth`, `SetFocusHealth`, `SetTargetPower` and `SetFocusPower` of `A_Admin` change that player or member.
- [x] A completed heal on a selected member changes the member.
- [x] A health change sends `UNIT_HEALTH` for each token of the unit: its own token, in a raid `raidN`, then `target`, then `focus`. INFERRED order. The stock raid frame registers these events only for its `raidN` unit (`CompactUnitFrame.lua`, `CompactUnitFrame_UpdateUnitEvents`). Power events do the same on the clients that get them.
- [x] A member without health is dead, also when only its health was set.
- [x] A selected member that leaves the group stays selected with its last values. UNKNOWN for the native client.
- [x] A unit outside the group keeps its own record in the selection.

## How it works

- [Unit identity](unit-guid-presence.md)

## Implementation inventory

- `crates/sim-base/src/lua_api/globals/unit_api.rs`: `canonical_unit` gives the own token of a selected unit, `tokens_of_unit` all its tokens.
- `src/lua_api/globals/targeting_verbs.rs`: `keep_selected_members` stores the last values before members leave.
- `src/lua_api/globals/group_verbs.rs`: `remove_member`, the only removal of one member.

## Tests asserting this spec

- `tests/selected_unit_state.rs`.

## Known gaps (current cycle)

- Aura changes of a selected member send `UNIT_AURA` only for its own token.
