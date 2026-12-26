# The targeting cursor of a cast

A cast that has no fitting unit waits for a click on one. While it waits, the player has the targeting cursor.

Sources: clean room answers 331, B to D, and 333, B. Labels: VERIFIED means on Retail, PTR, Forever and Mists. "VERIFIED on Mists" means INFERRED on the other clients. Era and Anniversary use the same rules: INFERRED. Wrath has no cursor here: UNKNOWN, because its cached vendor files show only a part of its consumers; there `SpellIsTargeting` is false and `SpellStopTargeting` returns nothing.

The target mask and the unit of a cast are in [spell class](spell-class.md).

## Start

- [ ] VERIFIED: a spell whose mask has a unit, but no enemy, starts the cursor if its unit is missing or refused. Examples: a heal without a friend with `autoSelfCast` off, a resurrection on a living friend, a spell for any unit without a target.
- [ ] VERIFIED: the start sends `CURRENT_SPELL_CAST_CHANGED(false)` only: no `UNIT_SPELLCAST_SENT`, no error.
- [ ] VERIFIED on Mists: the form, the range, a cooldown, the power and combat are checked before the start. If one fails, no cursor starts. INFERRED: their order, and that a cast which can wait for its cooldown starts the cursor.
- [ ] The use of an item waits in the same way. The item is not spent before the click.

## The unit token of the caller

- [ ] A known token without a unit, also `target` without a target, fails with the error of no target. It starts no cursor and does not use the target or the player. This is the same for a friend and an enemy in the mask. VERIFIED on Mists and Retail.
- [ ] `nil` and the empty text are no token: `selected_unit` gives the unit, and without a fitting one the cursor starts. VERIFIED on Mists.
- [ ] `none` does not use the target. A spell for a friend starts the cursor. A spell for an enemy fails: `SPELL_FAILED_BAD_TARGETS` with a target, the error of no target without one. VERIFIED on Mists and Retail.
- [ ] INFERRED: a text that is no unit token casts nothing and sends no event. INFERRED: `cursor`, which a macro can name, is a token.
- [ ] VERIFIED on Mists: a spell with an empty mask ignores the token and is sent.

## A new cast while one waits

VERIFIED on Mists is this order. On Retail, PTR and Forever, only the place of step 3 is VERIFIED: after the first checks and before the unit.

- [ ] 1. A running cast refuses the new one. The old cursor stays.
- [ ] 2. The same spell with a cooldown longer than the queue window ends without an event. The old cursor stays.
- [ ] 3. The old cast is cancelled with all its events.
- [ ] 4. The other checks of the new cast. If one fails, the old cursor is gone.
- [ ] 5. The unit, then the new cursor or the send.
- [ ] INFERRED (question 335 is open), Forever: a repeated shot with its form and a fitting unit starts before step 1. A running cast, a cooldown, the power and combat do not stop it. It ends the old cursor.

## Click

- [ ] VERIFIED: a fitting unit ends the cursor, and the cast goes to that unit. VERIFIED on Mists: `UNIT_SPELLCAST_SENT` comes first, then `CURRENT_SPELL_CAST_CHANGED(false)`. INFERRED: the start of the cast is the answer of the server and comes after both.
- [ ] VERIFIED on Mists: the click does not read the cooldown, the power and combat again.
- [ ] VERIFIED on Mists and Retail: a unit of the wrong kind sends no event and no text. The cast waits on.
- [ ] VERIFIED on Mists: a unit out of range ends the cast with `UI_ERROR_MESSAGE`, `UNIT_SPELLCAST_FAILED`, `CURRENT_SPELL_CAST_CHANGED(false)`. Only a supplied range fact (`A_Admin.SetSpellInRange`) puts a unit out of range. INFERRED: the text `SPELL_FAILED_OUT_OF_RANGE`.
- [ ] VERIFIED on Mists and Retail: `SpellTargetUnit` with a token without a unit ends the cast in the same way.
- [ ] `SpellTargetUnit(unit)` is the click. The vendor `SECURE_ACTIONS.target` calls it for a unit button.
- [ ] INFERRED from the vendor files: `CameraOrSelectOrMoveStop`, which the stock binding of the left button calls, gives the `mouseover` unit. The simulator has no units in the world, so this is the unit of the frame under the pointer. Without one the cast waits on.

## Cancel

- [ ] VERIFIED: `SpellStopTargeting()` returns true if a cast waited. The events are `UNIT_SPELLCAST_RETICLE_CLEAR`, `UNIT_SPELLCAST_FAILED_QUIET`, `CURRENT_SPELL_CAST_CHANGED(true)`, without an error.
- [ ] INFERRED from the vendor files: Escape, a right click on a unit button and `/stopspelltarget` use it.
- [ ] VERIFIED: a press of the right button on the world cancels the cast with the same events, and the press goes on. INFERRED: it is the press, not the release, and a frame over the world stops it. `TurnOrActionStop` alone does not cancel (INFERRED).
- [ ] INFERRED: the legacy `SetSpecialization`, which ends the running cast, cancels the waiting one too.
- [ ] VERIFIED on Mists and Retail: `UNIT_SPELLCAST_RETICLE_CLEAR` has a nil cast GUID and the spell ID. VERIFIED on Mists: the other events of the cast have one GUID, from the start of the cursor to the send or the end.

## Local failure

- [ ] VERIFIED: a spell with an enemy in its mask never starts the cursor. The order is `UI_ERROR_MESSAGE`, `UNIT_SPELLCAST_FAILED`, `CURRENT_SPELL_CAST_CHANGED(false)`, without `UNIT_SPELLCAST_SENT`.
- [ ] The code of the error differs between no target and a target that does not fit (VERIFIED). INFERRED: the texts are `ERR_GENERIC_NO_TARGET` and `SPELL_FAILED_BAD_TARGETS`.
- [ ] The third event follows each `UNIT_SPELLCAST_FAILED` of a cast. Known difference: Retail leaves it out for spells with a special attribute, which is UNKNOWN.

## Queries

- [ ] `SpellIsTargeting()` is true while a cast waits, also for one that the host supplies with `A_Admin.SetPendingTargetSpell`. A pending order of the pet on Forever is no spell.
- [ ] VERIFIED on Mists: `SpellCanTargetUnit(unit)` checks the kind of the unit as the click does, and is false without a waiting cast or without a unit. INFERRED: the range has no part in it. The wowless data (`data/products/*/apis.yaml`, commit 31323819d8) have the name for Retail, PTR, Forever, Mists, Era and Anniversary.
- [ ] `IsCurrentSpell`, `C_Spell.IsCurrentSpell` and `IsCurrentAction` for a spell action are true while the cast waits. VERIFIED on Mists for the first and the last.
- [ ] VERIFIED on Mists: each `CURRENT_SPELL_CAST_CHANGED` puts `ACTIONBAR_UPDATE_STATE` in the event queue. It comes later, one time for each flush.

## Not modelled

- Ground spells and `UNIT_SPELLCAST_RETICLE_TARGET`: the client table has no bit for a place.
- Known difference: VERIFIED, a spell with the party-member bit fails locally on Retail, PTR and Forever, and starts the cursor on Mists. The spell table has no such bit. The only spell of a player catalogue with it is Fire Shield of the imp, which the pet casts.
- Known difference: VERIFIED on Mists and Retail, bit 2048 of attribute word 5 lets a spell with an enemy and a friend in its mask start the cursor. No spell of the Era, Mists, Forever, Retail and PTR tables has the bit and both units.
- Known difference: `CURSOR_CHANGED` comes before each `CURRENT_SPELL_CAST_CHANGED` of the cursor (VERIFIED on Mists; at the click it comes before the send). The simulator does not send it, because the numbers of the cursor types are UNKNOWN.
- The picture of the cursor.

## Implementation inventory

- `src/lua_api/globals/combat_verbs/targeting_cursor.rs`
- `src/c_api/target_spell.rs`: `PendingTargetSpell`, the state
- `src/lua_api/globals/combat_verbs.rs`: `execute_on_unit`, `ends_before_send`
- `src/lua_api/globals/real/pet_bar.rs`: `register_world_click`
- `crates/sim-gui/src/iced_app/mouse.rs`: `press_right_on_world`

## Tests asserting this spec

- `tests/targeting_cursor.rs`, `tests/self_cast.rs`, `crates/sim-gui/src/iced_app/mouse_registration_tests.rs`
