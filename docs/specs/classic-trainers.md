# Classic class trainer

`A_Admin.OpenTrainer("Class")` opens the original `ClassTrainerFrame` on Era,
Anniversary and Wrath. The profession trainer is in
[classic-professions.md](classic-professions.md).

## Requirements

- The list holds the trainer spells of the character's class under skill line
  headers, lowest level first.
- A service is `used` when the spell or a higher rank is known, `available`
  when the level and the previous rank are met, otherwise `unavailable`.
- Buying an available service takes the price and learns the spell as
  `A_Admin.LearnSpell` does (`docs/specs/spell-usability.md`): `PLAYER_MONEY`,
  the learned event with the spellbook tab of the spell
  (`LEARNED_SPELL_IN_SKILL_LINE`, on Wrath `LEARNED_SPELL_IN_TAB`),
  `SPELLS_CHANGED` and `TRAINER_UPDATE`. INFERRED: the order.
- Era and Anniversary: the spellbook tab of the skill line lists the known spell; casting
  and the tooltip of a slot use that list.
- Wrath: the known spells are the spellbook membership. The names in the Wrath
  spellbook frame come from the Wrath spellbook work, not from the trainer.

Mists has no class trainer list: its characters learn class spells by level.

## Sources

- VERIFIED, client tables (`tools/gen_classic_class_trainers.py`): spell, class,
  level and skill line. Name, icon and rank come from the
  [client spell table](client-spell-table.md), the description from the
  [spell texts](tooltip-item-use-line.md) with the amounts of the character. Trainer spells are the rows with
  `AcquireMethod` 0 of the class skill lines, up to the level cap of the client
  (`DEFAULT_MAX_PLAYER_LEVEL`: Era and Anniversary 60, Wrath 80). Anniversary
  reads the Era file.
- VERIFIED: the tables hold helper spells with the name and rank of a class
  spell. INFERRED: of such spells the trainer teaches the one with a
  `SpellPower` cost, so each rank is in the list once. Without a cost
  difference, a spell that a trainer can teach (level above 1, with a
  description) wins over a helper (`tools/test_gen_classic_class_trainers.py`).
- INFERRED: price (12 copper x level x level). The client tables have no prices.
- INFERRED: the previous rank is found by name and rank number; the selection
  of rows (no talent rank spells, no spell ID from 100000, no race-restricted
  spell) and the event order.
- A spell without a spell text in the simulator (Mind Soothe, and Rend and Deadly
  Throw on Wrath: `book spells left out` in `data/item_effect_texts/provenance.json`)
  has the text of the client tables, with `?` for each value that the simulator does
  not have. Test: `a_spell_without_a_spell_text_has_a_description_with_question_marks`.

## Not modeled

Pet, riding and weapon trainers. Weapon and riding skills have no model here.
Starting spells (level 1) are not put in the spellbook.
