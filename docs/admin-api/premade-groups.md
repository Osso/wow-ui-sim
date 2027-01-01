# Premade Groups

> Not yet implemented. These functions are planned for a future admin API addition.

| Function | Description |
|----------|-------------|
| `A_Admin.AddPremadeListing(...)` | Add a listing to the premade group finder |
| `A_Admin.ClearPremadeListings()` | Remove all premade group listings |
| `A_Admin.UpdatePremadeListing(...)` | Update an existing premade group listing |

## Forever Vanilla-style Group Finder inputs

- `A_Admin.SetPremadeListingMembers(searchResultID, members)` replaces the `LfgSearchResultPlayerInfo` rows of one listing, in member-index order. Each row needs `className`, `classFilename`, `assignedRole`, `isLeader` and `lfgRoles = { tank, healer, dps }`; `name`, `level`, `areaName`, `specName` and `isLeaver` are optional. An unknown listing or a wrongly typed field raises an error.
- `A_Admin.SetSavedLFGListRoles({ tank, healer, dps })` sets the solo roles that `C_LFGListRoles.GetSavedRoles` returns (roles saved by an earlier session). Forever only.

## Mythic+ leaver status

`A_Admin.SetMythicPlusLeaver(flagged)` sets the local player's leaver flag on Retail and Forever. **INFERRED:** A changed value dispatches the documented `INSTANCE_LEAVER_STATUS_CHANGED(flagged)` event. This input does not set the Dungeon Finder deserter expiration.

## Dungeon cooldowns

`A_Admin.SetLFGRandomCooldownExpiration(deadline)` does for the random dungeon cooldown of the player what the next function does for the deserter one. `A_Admin.SetUnitLFGCooldown(unit, kind, active)` sets the cooldown of a group member; `kind` is `"deserter"` or `"random"`. See [the spec](../specs/dungeon-finder-cooldowns.md).

`A_Admin.SetLFGDeserterExpiration(deadline)` supplies an absolute `GetTime()` deadline in seconds, or `nil` to clear. The model dispatches `LFG_COOLDOWNS_UPDATED`. **INFERRED (R88h127):** `GetLFGDeserterExpiration()` returns the supplied future deadline and a falsy value when inactive; exact native absent-value arity and notification timing are UNKNOWN.
