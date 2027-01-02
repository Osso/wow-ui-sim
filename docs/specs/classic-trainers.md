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

Mists has no class trainer list: its characters learn class spells by level. The class tab
of the spellbook also has the spells that each player of the class gets from a portal trainer
or a quest: the teleports and portals of the faction of the character, and Death Gate. The
faction comes from the spell attributes (VERIFIED, client table); that a character has them at
their level is a choice of the simulator. Spells of tomes (the Polymorph variants, Ancient
Dalaran) are not in the book. Test: `the_class_tab_holds_the_taught_spells_of_the_faction`.
Known gap: the client puts the teleports and the portals in two flyouts of the book (INFERRED);
here each has its own row.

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
- INFERRED: a spell without a cost is also a helper when a spell with a cost, or a talent, has its
  name and only one of the two has a rank. Era: 19993 `Flash of Light` ("Heals a friendly target
  for 1."). Wrath: 20185, 20186, 34754, 64844, 47632 and 12494.
- VERIFIED: `SkillLineAbility` gives some costly spells to no class (`ClassMask` 0). Hurricane Rank 5
  on Wrath: 48467 has the cost and the channel and triggers 48466, as in the lower ranks, but only the
  free 48466 has the class. INFERRED: such a spell is taught by the class of its skill line when its
  rank is above 1 and the class has a spell or a talent with its name (Blood Strike 2 to 6, Aimed
  Shot 2 to 6).
- INFERRED: a spell without a class and without such a name is also of the class of its skill line
  when the Mists client gives the same spell ID to that class (`data/blizzard/spellbook/mists.tsv`): Spellsteal,
  Invisibility, Evocation, Hex, Lava Burst, Water Shield, Revive, Master's Call and Hymn of Hope
  on Wrath, Innervate and Evocation on Era. Its higher ranks follow.
- Mists no longer has five trainer spells of the shaman, so `TRAINED` in `tools/class_ability_rows.py`
  names them: Cure Toxins, Call of the Elements, Call of the Ancestors, Call of the Spirits (names checked with
  warcraft.wiki.gg, `Shaman_abilities_(Classic)`) and Tranquil Air Totem on Era
  (wowhead.com/classic/spell=25908). Their levels are those of the client tables.
- Not taught: unused spells (Felfire, Frozen Rune Weapon), spells of tomes (the Polymorph variants, the
  Dalaran versions), spells from a talent (Feral Charge, Metamorphosis) and from a quest (Eye of
  Acherus; Death Gate, which is in the book), and second copies (the starting ranks 52372 to 52375, Freezing Arrow 60202).
  The same rows make the Era and Wrath spellbooks (`tools/gen_classic_spellbook.py`).
  Tests: `trainer_teaches_the_ranks_that_the_tables_give_to_no_class`,
  `trainer_teaches_the_channeled_hurricane`, `trainer_teaches_the_spells_that_only_a_later_client_gives_to_the_class`. After a change of the trainer rows, run
  `tools/gen_item_effect_texts.py` and then the trainer generator again: each reads output of the other.
- INFERRED: price (12 copper x level x level). The client tables have no prices.
- INFERRED: the previous rank is found by name and rank number; the selection
  of rows (no talent rank spells, no spell ID from 100000, no race-restricted
  spell) and the event order.
- A spell without a spell text in the simulator has the text of the client tables, with `?` for each
  value that the simulator does not have. No row needs it now: Rend and Deadly Throw on Wrath have
  their weapon damage. Test: `a_description_has_the_value_of_the_spell_or_a_question_mark`.

## Not modeled

Pet, riding and weapon trainers. Weapon and riding skills have no model here.
Starting spells (level 1) are not put in the spellbook.
