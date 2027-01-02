# Learned spells on the action bars

A newly learned spell goes to empty action slots by itself. Evidence: clean room answers 275 C and 276 (Mists, Retail) and 545 (PTR, Forever), 717 (flyouts, mounts). Era and Anniversary follow Forever (INFERRED: their code was not readable, but the client has the setting, the event and the intro function). Wrath places nothing (INFERRED: its stock UI has no intro animation and no event for one).

## Which spells

- [ ] Only a spell that the player did not know. On Retail and PTR a spell of the class catalogue is known (INFERRED).
- [ ] Nothing if the CVar `AutoPushSpellToActionBar` is `0`, except a mount with the push flag and the event of a flyout that is on a slot already (VERIFIED, clean room answer 717).
- [ ] Retail and PTR: a newly collected mount with the flag 0x200 of its `Mount` row asks for a slot (VERIFIED, 717). INFERRED: not with the flag 0x100 (the two Soar mounts), and the events come after `COMPANION_LEARNED`.
- [ ] Nothing for a spell that is on a slot already, on any page. PTR and Forever look at slots 1-180, or at 181-360 with the gamepad interface.
- [ ] A spell that replaces a known spell takes its slots and gets no other slot.
- [ ] Retail and PTR: nothing for the spell of a talent that replaces another spell, while the other spell is on a slot (VERIFIED, clean room answers 276 and 710).
- [ ] Nothing for a spell outside `data/blizzard/auto_place/<client>.bin` (`tools/gen_auto_place.py`: passive spells, professions, mounts, companions, a rank above 1 and other spells that the client refuses).

## Which slots

- [ ] The page mask of the spell (`data/blizzard/auto_place/<client>.tsv`) selects pages; without a mask it is page 1. The Era client data has no masks. Each page of the mask gets the spell in its first empty slot.
- [ ] If no page took the spell, page 6 (slots 61-72, the bottom left bar) gets it.
- [ ] Shown page: the bonus bar page if a bonus bar is active, else page 1. No page is the shown one while the player has turned the main bar to another page.
- [ ] Shown page and page 6 as overflow: the slot stays empty and the spell waits in a queue of at most 24 entries. A queued slot is not free for the next queued spell. A full queue refuses the spell. Only Mists accepts a second entry of the same spell.
- [ ] Other pages: the slot is written at once, with `ACTIONBAR_SLOT_CHANGED`.
- [ ] Gamepad interface of PTR and Forever: no page is searched. The spell waits in the queue without a slot, and the stock UI selects the slot. INFERRED: this is the special path of answer 545.
- [ ] The seeded bar uses the same masks for the pages of the forms. On Wrath, Era and Anniversary these pages are a copy of page 1.
- [ ] A slot of a deleted macro is empty (INFERRED).

- [ ] Retail and PTR: a spell with the third column `flyout` (431280 and 460905, flyout 235) is placed as its flyout. INFERRED: the flyout must be in the catalog of `A_Admin.SetSpellFlyouts`; else the spell itself is placed. The flyout must be known, its member spells need not be; the spell must be a member and have bit 0x40 of `Attributes[15]` (VERIFIED, 717).

## Events and `SetBarSlotFromIntro`

- [ ] If the flyout of such a spell is on a slot already, no slot is written. The event is `SPELL_PUSHED_TO_FLYOUT_ON_ACTIONBAR(spellID, slot, position)` for the first slot of the flyout; the position is 1-12 (VERIFIED, clean room answer 710).

- [ ] Each selected slot sends `SPELL_PUSHED_TO_ACTIONBAR(spellID, slot, position)`; the position is 1-12. Without a slot the event has slot 0 and position 4 (INFERRED). INFERRED order: the learned event, `ACTIONBAR_SLOT_CHANGED` of the written slots, `SPELL_PUSHED_TO_ACTIONBAR`, `SPELLS_CHANGED`.
- [ ] Era, Anniversary, Mists and Retail: `SetBarSlotFromIntro(slot)` writes the queued spell of the slot, removes the entry and sends `ACTIONBAR_SLOT_CHANGED`. It does nothing for a slot that is not queued. The stock `IconIntroAnimation.lua` calls it at the end of its animation.
- [ ] PTR and Forever: `C_SpellBook.SetBarSlotFromIntro(spellID, slot)` writes the queued spell to the given slot, also if the queue has another slot. It does nothing for a spell that is not queued. `C_SpellBook.AbortSpellIntro(spellID)` removes the entry.
- [ ] An argument that is no number and no numeric string is the error `Usage: SetBarSlotFromIntro(slot)`.

## Known gaps

- A change of class or level fills the bar from the class data and does not use this rule.
- The Era tables have no list of mounts and flyout spells; the generator leaves these checks out there.
- The restore case of an attribute is not modeled: there is no stored server bar.
- The second check of talent definitions (another entry of the same choice node) has no effect of its own here: it ends the placement only for a spell that is on a slot.
- The server can name the slot; the simulator always searches.
- UNKNOWN: whether the queue survives a UI reload.
