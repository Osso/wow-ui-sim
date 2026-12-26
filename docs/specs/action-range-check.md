# Range check of action slots

The client checks the range of enabled action slots and tells the UI when the result changes. All clients except Wrath have `C_ActionBar.EnableActionRangeCheck(actionID, enable)` and `ACTION_RANGE_CHECK_UPDATE`. The Wrath button asks `IsActionInRange` in its own update (`FrameXML/ActionButton.lua:467`).

Source of the rules: clean room answer 326, part A. VERIFIED there on Retail, Forever, PTR and Mists, if no other label stands here. INFERRED on Era and Anniversary: the rules of Mists.

## Range of an action

- [ ] The event, `IsActionInRange`, `C_SpellBook.IsSpellBookItemInRange` and `C_Spell.EnableSpellRangeCheck` use one check (INFERRED for the last two). `IsActionInRange` gives true or false for a checked action and nil without a check.
- [ ] The distance comes only from the host input `A_Admin.SetSpellInRange` ([supplied range](issue13-spell-range.md#supplied-range)). There is no distance model, so an action without a supplied value has no check.
- [ ] The spell of an action:

| Action | Spell |
|---|---|
| Spell | itself, or its current replacement on the clients that have one |
| Macro | its current spell, or the use spell of its item, with the unit that the macro names |
| Item | its use spell; without one no check (INFERRED) |
| Mount | its spell |
| Equipment set, battle pet, flyout, empty slot | none, thus no check |

- [ ] The unit is the argument of `IsActionInRange`, else the unit of the macro, else the default. The default is the target. A helpful spell uses the player while the key of the modified click `SELFCAST` is held, and with `autoSelfCast` when the target is not friendly (INFERRED: the setting does not replace a friendly target).
- [ ] A missing unit has no check, nor has a dead unit or one with the wrong reaction for the spell. A passive spell and a spell on the player only have no check.

Known gap: a resurrection needs a dead unit, but the simulator refuses each dead unit, as its cast rule does.

## Enable

- [ ] The client counts per action slot, not per button: +1 for each enable, -1 for each disable. At exactly 0 the entry goes away. A disable too many leaves a negative entry; the simulator does not check it (INFERRED). Known gap: the client writes a log line for that disable, the simulator does not.
- [ ] The entry stays when the content of the slot changes. A page change moves no entry: the stock button disables the old slot and enables the new one.
- [ ] Retail and Mists make no check in the call. PTR and Forever check at once and send the event for each enable call (INFERRED on Forever for a repeated one).
- [ ] The simulator ignores a slot number outside the slots of the client (INFERRED).

## Event

- [ ] Each world update checks each enabled slot, before the `OnUpdate` handlers. The simulator goes slot by slot: check, then send.
- [ ] Payload: `slot, isInRange, checksRange`, two booleans.
- [ ] The first check of an entry always sends, also without a target: `(slot, false, false)`.
- [ ] Later an event goes out only if `checksRange` changes, or if `isInRange` changes while `checksRange` is true.
- [ ] When the check goes away, the event carries the old `isInRange`: `(slot, true, false)`.
- [ ] `ACTION_COMBAT_ACTION_RANGE_CHECK_UPDATE` (PTR only) is a different check and is never sent from this one.

## Cost

Without a supplied range no action is resolved and no macro is evaluated. With one, each enabled slot finds its spell in each world update, a macro slot once; without a value for that spell the check ends there. There is no store for the spell of a macro: its conditions read more state than a store could watch, for example combat, form, group and focus.

Tests: `tests/action_range_check.rs`, `tests/admin_combat_api.rs`, `tests/blizzard_ui/blizzard_actionbar/behavior_button_range_check.rs`.
