# Spell overrides

A committed talent can replace a spell that the player knows. Retail, PTR and Forever have override state; the classic clients have none. Evidence: clean room answer 364 (VERIFIED for the three clients), unless a line says otherwise.

## The rule

- [ ] One rule (`src/c_api/spell_overrides.rs`) gives the replacing spell to each reader. There is no second list.
- [ ] Sources: the committed talents of the active specialization, and `A_Admin.SetSpellOverride`, which stands for the override of an aura. A staged talent, also a staged choice of the hero tree, changes nothing before the commit.
- [ ] A talent replaces its base only if the player knows the base. INFERRED: the committed talent makes the replacing spell known. A supplied override needs no known spell.
- [ ] A talent that names its own spell as the base, or that has no spell, replaces nothing.
- [ ] The step repeats for the replacing spell. The tenth step gives the original spell.
- [ ] CHOSEN: a supplied override comes before a talent; between two talents of one base, the lower node wins. Native uses the first added one, except for some scored spells.
- [ ] `C_Spell.GetOverrideSpell(spell, spec, onlyKnown, ignored)`: `onlyKnown` false skips the test of the base; `ignored` is one replacing spell that does not count. CHOSEN: for another specialization than the active one, no talent counts.
- [ ] `C_SpellBook.FindSpellOverrideByID` always uses "only known".

## Readers

- [ ] An action slot keeps the base spell. `GetActionInfo`, `C_ActionBar.GetSpell`, the texture, the cooldown, the tooltip, the range, the use, the usability and the current state (`C_ActionBar.IsCurrentAction`) of the slot are those of the replacing spell. INFERRED: the range display of `EnterActionButton` too. The check of a slot for a spell (`FindSpellActionButtons`) uses the base.
- [ ] A spell name gives the replacing spell; a numeric ID stays as given ([identifiers](spell-identifier-resolver.md)).
- [ ] `C_SpellBook.FindBaseSpellByID` and `C_Spell.GetBaseSpell` go one step up, from an override to the spell that it replaces (VERIFIED for the first one, answer 279; INFERRED for the second one).
- [ ] A spellbook item: `actionID` is the base, `spellID` the replacing spell. The name, subtext, icon, cooldown, charges and tooltip are those of `spellID` (VERIFIED, answer 547); the power cost and the cast too (INFERRED). The replacing spell of a known base has no own item (answer 300).
- [ ] Numeric base ID (VERIFIED, answer 547): `C_Spell.GetSpellCooldown` and `GetSpellCharges` use the given spell. The first icon of `GetSpellTexture` and the tooltip of `GetSpellByID` are those of the replacing spell; the original icon is the own one. `GetSpellInfo.iconID` is the first icon (`SpellDocumentation.lua`).

## Events

- [ ] An override that starts, changes or ends sends, at the next event processing, `COOLDOWN_VIEWER_SPELL_OVERRIDE_UPDATED(base, replacement or nil)` and `SPELL_UPDATE_ICON(base)` for each base, then one `SPELLS_CHANGED`. The order is VERIFIED (answer 547). INFERRED: `SPELLS_CHANGED` comes with each change; the stock spellbook reads its rows on it. The native trigger is UNKNOWN.
- [ ] INFERRED: overrides that exist at login are announced once, at the first event processing: native adds them then too, and each addition sends the events.
- [ ] They come after `TRAIT_CONFIG_UPDATED` of the commit. CHOSEN: the native order of the two groups is UNKNOWN.

## Not done

- The scores of six spells that native compares when two overrides have one base.
