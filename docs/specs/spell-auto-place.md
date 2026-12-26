# Learned spells on the action bars

On Mists and Retail a newly learned spell goes to empty action slots by itself. Evidence: clean room answers 275 C and 276. The other clients place nothing here: PTR and Forever have their own `C_SpellBook` intro functions, and Wrath, Era and Anniversary have no data for this rule in the simulator.

## Which spells

- [ ] Only a spell that the player did not know. On Retail a spell of the class catalogue is known (INFERRED).
- [ ] Nothing if the CVar `AutoPushSpellToActionBar` is `0`.
- [ ] Nothing for a spell that is on a slot already, on any page.
- [ ] A spell that replaces a known spell takes its slots and gets no other slot.
- [ ] Nothing for a spell outside `data/auto_place/<client>.bin` (`tools/gen_auto_place.py`: passive spells, professions, mounts, companions and other spells that the client refuses).

## Which slots

- [ ] The page mask of the spell (`data/auto_place/<client>.tsv`) selects pages; without a mask it is page 1. Each page of the mask gets the spell in its first empty slot.
- [ ] If no page took the spell, page 6 (slots 61-72, the bottom left bar) gets it.
- [ ] Shown page: the bonus bar page if a bonus bar is active, else page 1. No page is the shown one while the player has turned the main bar to another page.
- [ ] Shown page and page 6 as overflow: the slot stays empty and the spell waits in a queue of at most 24 entries. A queued slot is not free for the next queued spell. A full queue refuses the spell. Retail refuses a second entry of the same spell.
- [ ] Other pages: the slot is written at once, with `ACTIONBAR_SLOT_CHANGED`.
- [ ] A slot of a deleted macro is empty (INFERRED).

## Events and `SetBarSlotFromIntro`

- [ ] Each selected slot sends `SPELL_PUSHED_TO_ACTIONBAR(spellID, slot, position)`; the position is 1-12. INFERRED order: the learned event, `ACTIONBAR_SLOT_CHANGED` of the written slots, `SPELL_PUSHED_TO_ACTIONBAR`, `SPELLS_CHANGED`.
- [ ] `SetBarSlotFromIntro(slot)` writes the queued spell of the slot, removes the entry and sends `ACTIONBAR_SLOT_CHANGED`. It does nothing for a slot that is not queued. The stock `IconIntroAnimation.lua` calls it at the end of its animation.
- [ ] An argument that is no number and no numeric string is the error `Usage: SetBarSlotFromIntro(slot)`.

## Known gaps

- No form or stance supplies a bonus bar: `has_bonus_action_bar` and `bonus_bar_index` have no writer outside the tests. A Mists druid in Cat Form therefore has page 1 as the shown page, in the stock bar too, and page 7 is written at once instead of through the queue.
- A change of class or level fills the bar from the class data and does not use this rule.
- Retail flyout spells with their own attribute are left out by the generator; `SPELL_PUSHED_TO_FLYOUT_ON_ACTIONBAR` is not sent.
- The checks of talent definitions and the restore case of an attribute are not modeled.
- The server can name the slot; the simulator always searches.
- UNKNOWN: whether the queue survives a UI reload.
