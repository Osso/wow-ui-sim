# Range check of action slots

The client checks the range of enabled action slots and tells the UI when the result changes. All clients except Wrath have `C_ActionBar.EnableActionRangeCheck(actionID, enable)` and `ACTION_RANGE_CHECK_UPDATE`. The Wrath button asks `IsActionInRange` in its own update (`FrameXML/ActionButton.lua:467`).

Source of the rules: clean room answers 326, part A, 328, which corrects 326, A3, and 329, B and E. VERIFIED there on Retail, Forever, PTR and Mists, if no other label stands here. INFERRED on Era and Anniversary: the rules of Mists.

## Range of an action

- [ ] The event, `IsActionInRange` and `C_Spell.EnableSpellRangeCheck` use one check (INFERRED for the default unit of the last). `IsActionInRange` gives true or false for a checked action and nil without a check.
- [ ] The distance comes only from the host input `A_Admin.SetSpellInRange` ([supplied range](issue13-spell-range.md#supplied-range)). There is no distance model, so an action without a supplied value has no check.
- [ ] The spell of an action:

| Action | Spell |
|---|---|
| Spell | itself, or its current replacement on the clients that have one |
| Macro | its current spell, or the use spell of its item, with the unit that the macro names |
| Item | its use spell; without one no check (INFERRED) |
| Mount | its spell |
| Equipment set, battle pet, flyout, empty slot | none, thus no check |

- [ ] The unit is the argument of `IsActionInRange`, else the unit of the macro, else the default. The default is the target. A helpful spell uses the player while the key of the modified click `SELFCAST` is held, also with a friendly target.
- [ ] The range does not read `autoSelfCast`: with a hostile target or without a target, a helpful spell has no check (VERIFIED on Retail; INFERRED on Mists, PTR and Forever), but the cast goes to the player. The key does not change a named unit.
- Known gap: with soft targeting, the client can take a friendly soft target (the role is INFERRED). The simulator does not.
- [ ] A missing unit has no check, nor has one with the wrong reaction for the spell. A spell without a unit in its [target mask](spell-class.md#the-class-is-not-the-target-mask), for example a passive spell or a spell on the player only, has no check.
- [ ] A dead unit: the target mask of the spell decides, not its effect (clean room answer 329, B; INFERRED on Era, Anniversary and Wrath). The bits are in the [spell table](client-spell-table.md).
  - The corpse of an ally takes a dead friendly player, the corpse of an enemy a dead hostile one. So Resurrection has a range result for a dead friend and nil for a living one.
  - Another spell takes a dead unit only if its mask has a corpse or a dead unit, or if bit 0 of `Attributes_2` is set, and its mask must also have the reaction of the unit. A heal gives nil. Soulstone 20707 has a result on Retail, PTR and Mists and nil on Forever, whose row does not have the bit.
  - A mask with a dead unit takes no living unit.
  - A corpse target of an effect (121) counts on Retail, PTR and Forever, not on Mists (VERIFIED); INFERRED: also not on Era, Anniversary and Wrath.
- Known gaps for a dead unit: the simulator has no corpse objects, so the range is that of the unit; natively it is that of the corpse, if one is found. A dead friend that is not a player, the third unit flag that also lets a dead unit pass, the party and raid parts of the mask, and the newer spells with another source of the mask are not modeled. A hostile target counts only from the first target of the spell. The reaction rule for a living unit and the cast rule wait for clean room question 324.

## Enable

- [ ] The client counts per action slot, not per button: +1 for each enable, -1 for each disable. At exactly 0 the entry goes away. A disable too many leaves a negative entry, and each update checks it too: the first check sends an event (VERIFIED on Retail; INFERRED on Mists, PTR and Forever). An enable call from -1 to 0 removes the entry without an event; natively PTR and Forever have no defined result there. Known gap: the client writes a log line for that disable, the simulator does not.
- [ ] The entry stays when the content of the slot changes. A page change moves no entry: the stock button disables the old slot and enables the new one.
- [ ] Retail and Mists make no check in the call. PTR and Forever check at once and send the event for each enable call that leaves an entry, also with a negative count (INFERRED on Forever for a repeated one).
- [ ] INFERRED: the slot argument is read as in the queries of the action bar ([slot argument](action-count-outputs.md)). A slot number outside the slots of the client is ignored; a missing slot or a value that is no slot number is a usage error.

## Event

- [ ] Each world update checks each enabled slot, before the `OnUpdate` handlers. The simulator goes slot by slot: check, then send.
- [ ] Payload: `slot, isInRange, checksRange`, two booleans.
- [ ] The first check of an entry always sends, also without a target: `(slot, false, false)`.
- [ ] Later an event goes out only if `checksRange` changes, or if `isInRange` changes while `checksRange` is true.
- [ ] When the check goes away, the event carries the old `isInRange`: `(slot, true, false)`.
- [ ] `ACTION_COMBAT_ACTION_RANGE_CHECK_UPDATE` (PTR only) is a different check and is never sent from this one.

## Cost

Without a supplied range no action is resolved and no macro is evaluated. With one, each enabled slot finds its spell in each world update, a macro slot once; without a value for that spell the check ends there. There is no store for the spell of a macro: its conditions read more state than a store could watch, for example combat, form, group and focus.

## Cast without a unit

- [ ] A helpful spell goes to the player while the `SELFCAST` key is held, also with a friendly target (clean room answer 328, B4: VERIFIED on Retail; INFERRED on the other clients).
- Known gap: with `autoSelfCast` off, a helpful spell without a friendly target must not go to the player (VERIFIED). The simulator sends it to the player with each value of the setting. The repair needs the target rules of each spell.

Tests: `tests/combat_verbs.rs`, `tests/action_range_check.rs`, `tests/admin_combat_api.rs`, `tests/blizzard_ui/blizzard_actionbar/behavior_button_range_check.rs`.
