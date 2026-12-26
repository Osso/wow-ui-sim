# Shapeshift forms

`GetNumShapeshiftForms` and `GetShapeshiftFormInfo` give the forms of the stance bar. The stock bar reads them again for `UPDATE_SHAPESHIFT_FORMS` (`Blizzard_ActionBar/Shared/StanceBar.lua`, `FrameXML/BonusActionBarFrame.lua` of Wrath).

## Data

`tools/gen_shapeshift_forms.py` writes `data/shapeshift_forms/<client>.tsv` from the DB2 tables of the client. Anniversary reads the Era table.

## What it must do

- [ ] Wrath, Mists, Era, Anniversary and Forever: the list holds the known spells of the table. INFERRED: a table spell can be learned and has a shapeshift aura, or has bit 0x10 of `SpellMisc.Attributes_2` (paladin auras and seals, hunter aspects, death knight presences).
- [ ] INFERRED: the order is `SpellShapeshift.StanceBarOrder` (0 without a record), then the spell ID.
- [ ] INFERRED: only the last known rank of a chain is in the list. The chain is `SkillLineAbility.SupercedesSpell`; Mists also has `SpecializationSpells.OverridesSpellID`.
- [ ] Retail and PTR keep a scenario list for each class (INFERRED membership and order).
- [ ] The list follows a change of class, level, race, specialization and known spells. A form that stays in the list stays active.
- [ ] `UPDATE_SHAPESHIFT_FORMS` follows `SPELLS_CHANGED` and only when the list changed. A class change on Retail, PTR and Forever always sends it.
- [ ] A completed cast of a listed spell and `CastShapeshiftForm` do the same: they enter the form, or leave it when it is active. A spell whose form has the flag 0x2 of `SpellShapeshiftForm.Flags` (warrior stances, monk stances) stays active and sends no event.
- [ ] The texture is a path on Wrath and a file ID on the other clients of the table.

## Known gaps

- The bonus bar offset of the table selects only the [seeded form pages](spell-usability.md). A form does not show its page yet.
- UNKNOWN: which form a new warrior or monk has. The simulator starts without one.
- The active state of a paladin aura does not follow the buff: a second cast makes the button inactive and the buff stays.

## Tests

- `tests/shapeshift_forms.rs`
- `tests/c_shapeshift_globals.rs`
- `tests/tooltip_basic.rs`: `test_set_shapeshift_populates_spell_tooltip`
- `tests/forever_audit6_consumers.rs`: `stance_hover_follows_the_active_class`
