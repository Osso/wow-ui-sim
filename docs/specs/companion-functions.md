# Companion functions

`GetNumCompanions`, `GetCompanionInfo`, `CallCompanion`, `DismissCompanion` and `PickupCompanion` read two lists of spells: "MOUNT" and "CRITTER". All seven clients have them.

Unless a line says otherwise: VERIFIED on Retail and Mists (clean room answer 315, D and E), INFERRED on the other clients.

## What it must do

- [ ] The type is in upper or lower case. A missing or bad type, and an index that is 0 or not a number, give the error `Usage: NAME(type, index)`, or `Usage: NAME(type)` for the two functions without an index. An index outside the list does nothing. UNKNOWN on Wrath: there `CallCompanion` and `PickupCompanion` do nothing for the index 0, and an index that is not a number is an argument error.
- [ ] The "MOUNT" list has the spell of each collected mount one time, in the order of the names. A mount with the flag 0x100 of its `Mount` row (the chargers of the paladin and Soar; Retail and PTR only) is no companion: it is not in the list, and the cursor and an action give `"spell"`. VERIFIED (717): this flag takes the mount out of the list and out of `GetActionInfo`, also for a macro that shows the spell. INFERRED: the name of the mount stands for the name of its creature, without its case.
- [ ] `GetNumCompanions(type)` gives the length of the list.
- [ ] `GetCompanionInfo(type, index)` gives no values for a mount of the journal. On Wrath, which has no journal, it gives the creature ID, the name, the spell ID, the icon and 1 or nil for the active companion.
- [ ] `GetCompanionCooldown(type, index)` gives the start, the duration and 1 for the cooldown of the spell. Only Mists, Era, Anniversary and Wrath have it. INFERRED: the values on the first three.
- [ ] `CallCompanion(type, index)` casts the spell with the common cast: no journal check, no dismount before it, and a second call casts again.
- [ ] `DismissCompanion(type)` cancels each active aura of the list. Without one it does nothing and sends no event. It does not end a mount that is not in the list.
- [ ] `PickupCompanion(type, index)` puts the spell on the cursor, also on Retail. A cursor that holds a spell only becomes empty. An addon cannot call it in combat.
- [ ] On the cursor the spell of a mount gives `"companion"`, its index in the list or 0, and `"MOUNT"`. In an action it gives `"companion"`, the spell ID and `"MOUNT"`. On Wrath both give `"spell"` (UNKNOWN).
- [ ] A changed list sends `COMPANION_LEARNED` or `COMPANION_UNLEARNED`, then `COMPANION_UPDATE` without a type. INFERRED: the order. `COMPANION_UPDATE` with a type is a changed companion.

## Implementation inventory

- `src/lua_api/globals/real/companions.rs` — the functions and the lists.
- `crates/sim-system/src/lua_api/globals/real/wrath_legacy/companions.rs` — the critters, the rows and the cooldown of Wrath.
- `src/lua_api/globals/inventory_verbs.rs` — the values of the cursor and the action.

## Tests asserting this spec

- `tests/companion_functions.rs`
- `tests/mount_summon.rs`
- `tests/wrath_character_pane.rs`, `tests/wrath_s49_companion.rs`

## Known gaps

- The "CRITTER" list is empty outside Wrath: the simulator has no data of the spells that summon a critter.
