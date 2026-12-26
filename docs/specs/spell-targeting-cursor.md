# The targeting cursor of a cast

A cast that has no fitting unit waits for a click on one. While it waits, the player has the targeting cursor.

Source: clean room answer 331, B to D. Labels: VERIFIED means on Retail, PTR, Forever and Mists. Era and Anniversary use the same rules: INFERRED. Wrath has no cursor here: UNKNOWN, because its cached vendor files show only a part of its consumers; there `SpellIsTargeting` is false and `SpellStopTargeting` returns nothing.

The target mask and the unit of a cast are in [spell class](spell-class.md).

## Start

- [ ] VERIFIED: a spell whose mask has a unit, but no enemy, starts the cursor if its unit is missing or refused. Examples: a heal without a friend with `autoSelfCast` off, a resurrection on a living friend, a spell for any unit without a target.
- [ ] VERIFIED: the start sends `CURRENT_SPELL_CAST_CHANGED(false)` only: no `UNIT_SPELLCAST_SENT`, no error.
- [ ] INFERRED: combat, a running cast, a cooldown and the power are checked before the start. `refuse_cast_now` holds these checks.
- [ ] INFERRED: the next cast that starts or waits cancels the first one.
- [ ] The use of an item waits in the same way. The item is not spent before the click.
- [ ] INFERRED: a named unit that does not exist gives a local failure and no cursor, except `target`.

## Click

- [ ] VERIFIED: a fitting unit ends the cursor, `CURRENT_SPELL_CAST_CHANGED(false)` follows, and the cast goes to that unit. INFERRED: `UNIT_SPELLCAST_SENT` comes after it.
- [ ] `SpellTargetUnit(unit)` is the click. The vendor `SECURE_ACTIONS.target` calls it for a unit button.
- [ ] INFERRED from the vendor files: `CameraOrSelectOrMoveStop`, which the stock binding of the left button calls, gives the `mouseover` unit. The simulator has no units in the world, so this is the unit of the frame under the pointer.
- UNKNOWN: what a click on a unit that the spell cannot have does. The cast waits on, without an event.

## Cancel

- [ ] VERIFIED: `SpellStopTargeting()` returns true if a cast waited. The events are `UNIT_SPELLCAST_RETICLE_CLEAR`, `UNIT_SPELLCAST_FAILED_QUIET`, `CURRENT_SPELL_CAST_CHANGED(true)`, without an error.
- [ ] INFERRED from the vendor files: Escape, a right click on a unit button and `/stopspelltarget` use it.
- [ ] INFERRED: the legacy `SetSpecialization`, which ends the running cast, cancels the waiting one too.
- UNKNOWN: whether the first two events have the same cast GUID. The simulator gives them one.

## Local failure

- [ ] VERIFIED: a spell with an enemy in its mask never starts the cursor. The order is `UI_ERROR_MESSAGE`, `UNIT_SPELLCAST_FAILED`, `CURRENT_SPELL_CAST_CHANGED(false)`, without `UNIT_SPELLCAST_SENT`.
- [ ] The code of the error differs between no target and a target that does not fit (VERIFIED). INFERRED: the texts are `ERR_GENERIC_NO_TARGET` and `SPELL_FAILED_BAD_TARGETS`.
- [ ] The third event follows each `UNIT_SPELLCAST_FAILED` of a cast. Known difference: Retail leaves it out for spells with a special attribute, which is UNKNOWN.

## Queries

- [ ] `SpellIsTargeting()` is true while a cast waits, also for one that the host supplies with `A_Admin.SetPendingTargetSpell`. A pending order of the pet on Forever is no spell.
- [ ] INFERRED: `SpellCanTargetUnit(unit)` has the target check of the click, and is false without a waiting cast. The wowless data (`data/products/*/apis.yaml`, commit 31323819d8) have the name for Retail, PTR, Forever, Mists, Era and Anniversary.

## Not modelled

- Ground spells and `UNIT_SPELLCAST_RETICLE_TARGET`: the client table has no bit for a place.
- Known difference: VERIFIED, a spell with the party-member bit fails locally on Retail, PTR and Forever, and starts the cursor on Mists. The spell table has no such bit. The only spell of a player catalogue with it is Fire Shield of the imp, which the pet casts.
- Known difference: VERIFIED, one special attribute lets a harmful spell with a friend in its mask start the cursor. The attribute is UNKNOWN.
- The picture of the cursor and its event.
- UNKNOWN: `IsCurrentSpell` and `IsCurrentAction` while the cast waits.

## Implementation inventory

- `src/lua_api/globals/combat_verbs/targeting_cursor.rs`
- `src/c_api/target_spell.rs`: `PendingTargetSpell`, the state
- `src/lua_api/globals/combat_verbs.rs`: `execute_spell`, `refuse_blocked_cast`, `refuse_cast_now`
- `src/lua_api/globals/real/pet_bar.rs`: `register_world_click`

## Tests asserting this spec

- `tests/targeting_cursor.rs`, `tests/self_cast.rs`
