# The targeting cursor of a cast

A cast that has no fitting unit or item waits for a click on one. While it waits, the player has the targeting cursor.

Sources: clean room answers 331, B to D, 333, B, and 335, which corrects 333, B2. Labels: VERIFIED means on Retail, PTR, Forever and Mists. "VERIFIED on Mists" means INFERRED on the other clients. Era and Anniversary use the same rules: INFERRED. Wrath has no cursor here: UNKNOWN, because its cached vendor files show only a part of its consumers; there `SpellIsTargeting` is false and `SpellStopTargeting` returns nothing.

The target mask and the unit of a cast are in [spell class](spell-class.md).

## Start

- [ ] VERIFIED: a spell whose mask has a unit, but no enemy, starts the cursor if its unit is missing or refused. Examples: a heal without a friend with `autoSelfCast` off, a resurrection on a living friend, a spell for any unit without a target.
- [ ] VERIFIED: the start sends `CURSOR_CHANGED` and `CURRENT_SPELL_CAST_CHANGED(false)` only: no `UNIT_SPELLCAST_SENT`, no error.
- [ ] VERIFIED on Mists: the form, the range, a cooldown, the power and combat are checked before the start. If one fails, no cursor starts. INFERRED: their order. A cooldown that ends inside the queue window does not stop the cursor (VERIFIED on Forever and Mists).
- [ ] The use of an item waits in the same way. The item is not spent before the click.

- [ ] On Retail and PTR a spell for a garrison follower or a mission waits too, and no click in the world ends it ([contract](garrison-spell-targets.md)).

## A spell for an item

- [ ] A spell whose target mask has an item (0x4010) waits for an item, and an upgrade of an heirloom (0x200000) for the ID of one. Neither looks at the target. `SpellCanTargetItem` and `SpellCanTargetItemID` tell which one waits.
- [ ] These give the item: `UseContainerItem`, `UseInventoryItem`, `PickupInventoryItem` without an item on the cursor (VERIFIED, answer 539), `SpellTargetItem`, and a click on the last trade slot of the partner, the one that is not traded (VERIFIED on Retail and Forever, answer 657; the other slots do nothing). The item itself is not used, worn or picked up.
- [ ] `SpellTargetItem` takes an item ID, a link or a part of the name of an item that the player wears or carries (VERIFIED on Retail and Forever, answer 541; INFERRED on the other clients, whose `SecureTemplates.lua` calls it). Another item changes nothing.
- [ ] `UseInventoryItem` and `UseContainerItem` cancel a spell that waits for something else than an item, with the events of a cancel (VERIFIED on Retail, and for a worn item on Forever, answer 657). INFERRED: the item is then used.
- [ ] The item fits by the class, the subclasses and the slots of `SpellEquippedItems` (`data/blizzard/spell_requirements/CLIENT-item-targets.tsv`). INFERRED: an item that does not fit keeps the cursor, as a wrong unit does.
- [ ] While an enchantment waits, `C_Spell.TargetSpellIsEnchanting` is true and `C_Item.DoesItemMatchTargetEnchantingSpell` tells which items fit. The stock bags dim the others.
- [ ] The heirlooms have [their own rules](heirloom-upgrades.md).
- Not modelled: the enchantment on the item after the cast, and the item check of lock picking (0x4000), disenchanting and prospecting, which take each item here.

## The unit token of the caller

- [ ] A known token without a unit, also `target` without a target, fails with the error of no target. It starts no cursor and does not use the target or the player. This is the same for a friend and an enemy in the mask. VERIFIED on Mists and Retail.
- [ ] `nil` and the empty text are no token: `selected_unit` gives the unit, and without a fitting one the cursor starts. VERIFIED on Mists.
- [ ] `none` does not use the target. A spell for a friend starts the cursor. A spell for an enemy fails: `SPELL_FAILED_BAD_TARGETS` with a target, the error of no target without one. VERIFIED on Mists and Retail.
- [ ] INFERRED: a text that is no unit token casts nothing and sends no event. INFERRED: `cursor`, which a macro can name, is a token.
- [ ] VERIFIED on Mists: a spell with an empty mask ignores the token and is sent.

## A new cast while one waits

Corrections of answer 335 to answer 333, B2:

- Wrong: "We saw no toggle in the decoded parts of UseAction and CastSpellByName in M." True: both call a small toggle function before the cast engine. VERIFIED on Mists and Forever.
- Wrong: step 1 "Another cast is in progress checks". True: the engine does not refuse a spell because the player is casting. VERIFIED on Forever and Mists. The check at that place is a limit for one key press: after one spell with a global cooldown was used in the same key press, a second one ends quietly. VERIFIED on Forever and Mists.

This order is VERIFIED on Forever and Mists. On Retail and PTR, the steps 2 to 5 are VERIFIED, and the list of the checks in step 4 is INFERRED.

- [ ] 1. The toggle: the click on an active spell cancels it and casts nothing. The old cursor stays. `!Name` has no toggle.
- [ ] 2. The limit of one macro run (VERIFIED on Retail and Forever, answer 710, which narrows answer 335; INFERRED on the other clients): after one sent spell with a global cooldown, a second one in the same run ends without an event, for example with two `/cast` lines. The next run starts new, also while the cooldown runs, and a key and a mouse button do the same. INFERRED: each sent spell of this kind counts, and a refused one does not. A cast outside a macro has no such limit. Test: `tests/targeting_cursor.rs::one_macro_run_sends_one_spell_with_a_global_cooldown`.
- [ ] 2b. The same spell ends without an event if it is cast or waits, and if the greater of its cooldown and the rest of the running cast is longer than the queue window. The old cursor stays. INFERRED: a repeated use of an item during its cast ends here too, without a look at the window.
- [ ] 3. The old cast is cancelled with all its events.
- [ ] 4. The other checks of the new cast. If one fails, the old cursor is gone.
- [ ] 5. The unit, then the new cursor or the send.

## The send during a cast or a cooldown

VERIFIED on Forever and Mists: the client sends the cast at once, also during another cast. What the server does is INFERRED:

- [ ] A cast waits if the running cast and the cooldown end inside the queue window. One cast waits, the last one.
- [ ] During a longer cast it is refused with `UNIT_SPELLCAST_FAILED_QUIET`. An item does not wait for a cast.
- [ ] A cast that waits sends `UNIT_SPELLCAST_SENT` at the press, or at the click on its unit, and none at its start. It keeps the unit of that moment, and its start does not touch the cursor of a later spell. The event is a message of the server (VERIFIED on Mists and Retail, answer 113, item 15), so its time is INFERRED.
- [ ] After a click on the unit, the cast waits for each cooldown, also one longer than the queue window.
- [ ] If the form, combat, the power or the range stops the cast at its start, it ends with `UNIT_SPELLCAST_FAILED` and `CURRENT_SPELL_CAST_CHANGED(false)`. UNKNOWN: its error text; here it has none.
- [ ] A sent cast that `SpellCancelQueuedSpell` or a later cast removes from the queue ends with `UNIT_SPELLCAST_FAILED_QUIET`. Without an end event, the stock `/castsequence` waits for it forever.

## Auto repeat

Each client with the cursor rules has it, for each spell with `SpellFlag::AutoRepeat` in its [spell table](client-spell-table.md): value 32 in attribute word 2. Auto Shot 75 and Shoot 5019 have it on each client. PTR and Retail follow Forever, Era and Anniversary follow Mists where a line names only Forever and Mists (INFERRED). Auto Shot has no global cooldown. Shoot has 1.5 s on Retail, PTR and Mists, and none on Forever, Era and Anniversary.

- [ ] VERIFIED on Forever and Mists: it has the order and the checks of each other spell. `START_AUTOREPEAT_SPELL` comes after the send. A running cast does not stop it. INFERRED: it does not wait for the server.
- [ ] VERIFIED on Forever and Mists: the second use of `UseAction` or `CastSpellByName` stops it with one `STOP_AUTOREPEAT_SPELL`, also during a cooldown, without a cast and an error. `!Name` sends the cast again without a second START.
- [ ] `CastSpellByID` stops it only with a true third argument, as for the other active spells (VERIFIED on Retail, answer 305; INFERRED on Forever).
- [ ] VERIFIED on Forever and Mists: another auto repeat sends a second START without a STOP.
- [ ] VERIFIED on Forever and Mists: a local failure of the active auto repeat stops it. INFERRED: a quiet failure does not, and STOP is the last event.
- [ ] INFERRED: the global cooldown of the spell starts after `START_AUTOREPEAT_SPELL`.
- [ ] A cast of the active auto repeat during a cooldown that is longer than the queue window: on Mists it ends without an event and the repeat goes on (VERIFIED; INFERRED on Era and Anniversary). On Retail, PTR and Forever it is an ordinary failure, which stops the repeat (INFERRED).
- [ ] `IsAutoRepeatAction` is true for a slot whose spell, item or macro result is the active auto repeat ([contract](action-repeat-active.md)). The stock button then shows its check mark and flashes.
- [ ] It needs its weapon, [as each other spell](spell-usability.md): a wand for Shoot, a bow, gun or crossbow for Auto Shot (`SpellEquippedItems`, `data/blizzard/spell_requirements/`). Without it the cast ends with the error `SPELL_FAILED_EQUIPPED_ITEM_CLASS` and `UNIT_SPELLCAST_FAILED` (INFERRED).
- [ ] Another spell of the player stops Shoot with `STOP_AUTOREPEAT_SPELL` after its send. Auto Shot goes on, and an item stops neither (INFERRED).
- Not modelled: the shots.

## Click

- [ ] VERIFIED: a fitting unit ends the cursor, and the cast goes to that unit. VERIFIED on Mists: `UNIT_SPELLCAST_SENT` comes first, then `CURRENT_SPELL_CAST_CHANGED(false)`. INFERRED: the start of the cast is the answer of the server and comes after both.
- [ ] VERIFIED on Mists: the click does not read the cooldown, the power and combat again. VERIFIED on Forever for the cooldown.
- [ ] VERIFIED on Mists and Retail: a unit of the wrong kind sends no event and no text. The cast waits on.
- [ ] VERIFIED on Mists: a unit out of range ends the cast with `UI_ERROR_MESSAGE`, `UNIT_SPELLCAST_FAILED`, `CURRENT_SPELL_CAST_CHANGED(false)`. Only a supplied range fact (`A_Admin.SetSpellInRange`) puts a unit out of range. INFERRED: the text `SPELL_FAILED_OUT_OF_RANGE`.
- [ ] VERIFIED on Mists and Retail: `SpellTargetUnit` with a token without a unit ends the cast in the same way.
- [ ] `SpellTargetUnit(unit)` is the click. The vendor `SECURE_ACTIONS.target` calls it for a unit button.
- [ ] INFERRED from the vendor files: `CameraOrSelectOrMoveStop`, which the stock binding of the left button calls, gives the `mouseover` unit. The simulator has no units in the world, so this is the unit of the frame under the pointer. Without one the cast waits on.

## Ground spells

A ground spell has a place in its target mask (`SpellTargetRestrictions.Targets`, value 0x40), such as Blizzard, Rain of Fire and Distract. Retail, PTR and Forever have the bit in their tables.

- [ ] VERIFIED on Mists, INFERRED on the other clients: the cast waits for the place with each target, also with an enemy. The events are `CURSOR_CHANGED`, `CURRENT_SPELL_CAST_CHANGED(false)`, then `UNIT_SPELLCAST_RETICLE_TARGET` with the unit, a nil cast GUID and the spell ID.
- [ ] A left click on the world sends the cast, which has no unit. The stock functions `CameraOrSelectOrMoveStart` and `CameraOrSelectOrMoveStop` are this click for a script.
- [ ] VERIFIED on Retail and Forever (answer 718, A): while the cast waits for a place, frames get no `OnMouseDown`, `OnMouseUp`, `OnClick` and `OnEnter`. INFERRED: the click on a frame goes to the world, a frame that has the pointer keeps it, and `OnLeave` comes as usual.
- [ ] The cancel is the one of the other spells. A right press cancels also above a frame (INFERRED).
- [ ] VERIFIED on Mists: the unit `cursor` sends the cast at once. INFERRED: `player` and the self-cast key do so too, at the place of the player, and each other unit keeps the cursor.

## Cancel

- [ ] VERIFIED: `SpellStopTargeting()` returns true if a cast waited. The events are `UNIT_SPELLCAST_RETICLE_CLEAR`, `UNIT_SPELLCAST_FAILED_QUIET`, `CURRENT_SPELL_CAST_CHANGED(true)`, without an error.
- [ ] INFERRED from the vendor files: Escape, a right click on a unit button and `/stopspelltarget` use it.
- [ ] VERIFIED: a press of the right button on the world cancels the cast with the same events, and the press goes on. INFERRED: it is the press, not the release, and a frame over the world stops it. `TurnOrActionStop` alone does not cancel (INFERRED).
- [ ] INFERRED: the legacy `SetSpecialization`, which ends the running cast, cancels the waiting one too.
- [ ] VERIFIED on Mists and Retail: `UNIT_SPELLCAST_RETICLE_CLEAR` has a nil cast GUID and the spell ID, and no cast bar ID. VERIFIED on Mists: the other events of the cast have one GUID, from the start of the cursor to the send or the end.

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

- The limit of one spell with a global cooldown for each key press (VERIFIED on Forever and Mists).
- Ground spells on Mists and Era: their client tables do not have the bit for a place yet, so these spells are sent at once.
- The place itself: the simulator has no world, so each click gives a place, and no place is out of range.
- Known difference: VERIFIED, a spell with the party-member bit fails locally on Retail, PTR and Forever, and starts the cursor on Mists. The spell table has no such bit. The only spell of a player catalogue with it is Fire Shield of the imp, which the pet casts.
- Known difference: VERIFIED on Mists and Retail, bit 2048 of attribute word 5 lets a spell with an enemy and a friend in its mask start the cursor. No spell of the Era, Mists, Forever, Retail and PTR tables has the bit and both units.
- [ ] VERIFIED on Mists (answer 333, B7), on Retail for the event: `CURSOR_CHANGED` comes before each `CURRENT_SPELL_CAST_CHANGED` of the cursor; at the click it comes before the send. VERIFIED on Retail, PTR, Forever and Mists (answer 539): its values are `true, 0, 0` and the present virtual ID, because no cursor content is held, and it comes only if the picture changes. INFERRED on Era and Anniversary.
- [ ] The pickup of a bag item first cancels the waiting cast, also if the item is locked. VERIFIED on the same four clients.
- The picture of the cursor.

## Implementation inventory

- `src/lua_api/globals/combat_verbs/targeting_cursor.rs`
- `src/c_api/target_spell.rs`: `PendingTargetSpell`, the state
- `src/lua_api/globals/combat_verbs.rs`: `execute_on_unit`, `ends_before_send`, `receive_sent_cast`, `start_waiting_cast`
- `src/c_api/c_spell/auto_repeat.rs`
- `src/lua_api/globals/real/shapeshift.rs`: `cancel_active_spell`, the toggle
- `src/lua_api/globals/real/pet_bar.rs`: `register_world_click`
- `crates/sim-gui/src/iced_app/mouse.rs`: `press_right_on_world`, `click_left_on_world`, `frames_ignore_mouse`

## Tests asserting this spec

- `tests/targeting_cursor.rs`, `tests/self_cast.rs`, `crates/sim-gui/src/iced_app/mouse_registration_tests.rs`
