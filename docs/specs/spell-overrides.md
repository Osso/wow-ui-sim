# Spell overrides

A committed talent can replace a spell that the player knows. Retail, PTR and Forever have override state; the classic clients have none. Evidence: clean room answer 364 (VERIFIED for the three clients), unless a line says otherwise.

## The rule

- [ ] One rule (`src/c_api/spell_overrides.rs`) gives the replacing spell to each reader. There is no second list.
- [ ] Sources: the committed talents of the active specialization, and `A_Admin.SetSpellOverride`, which stands for the override of an aura. A staged talent replaces nothing.
- [ ] A talent replaces its base only if the player knows the base. A supplied override needs no known spell.
- [ ] A talent that names its own spell as the base, or that has no spell, replaces nothing.
- [ ] The step repeats for the replacing spell. The tenth step gives the original spell.
- [ ] CHOSEN: a supplied override comes before a talent; between two talents of one base, the lower node wins. Native uses the first added one, except for some scored spells.
- [ ] `C_Spell.GetOverrideSpell(spell, spec, onlyKnown, ignored)`: `onlyKnown` false skips the test of the base; `ignored` is one replacing spell that does not count. CHOSEN: for another specialization than the active one, no talent counts.
- [ ] `C_SpellBook.FindSpellOverrideByID` always uses "only known".

## Readers

- [ ] An action slot keeps the base spell. `GetActionInfo`, `C_ActionBar.GetSpell`, the texture, the cooldown, the tooltip, the range and the use of the slot are those of the replacing spell. The check of a slot for a spell (`FindSpellActionButtons`) uses the base.
- [ ] A spell name gives the replacing spell; a numeric ID stays as given ([identifiers](spell-identifier-resolver.md)).
- [ ] `C_SpellBook.FindBaseSpellByID` and `C_Spell.GetBaseSpell` go one step up, from an override to the spell that it replaces (VERIFIED for the first one, answer 279; INFERRED for the second one).
- [ ] A spellbook item: `actionID` is the base, `spellID` the replacing spell (`SpellBookDocumentation.lua`: "Will be the overriding spellID if spell is overriden, otherwise will match actionID"). INFERRED: `name` and `iconID` are those of `spellID`. The replacing spell of a known base has no own item (answer 300).

## Not done

- The events of an override that starts or ends (`SPELL_UPDATE_ICON`, `COOLDOWN_VIEWER_SPELL_OVERRIDE_UPDATED`, `SPELLS_CHANGED`).
- The visible spell and the override icon of a talent definition.
