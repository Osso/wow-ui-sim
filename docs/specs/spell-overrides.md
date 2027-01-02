# Spell overrides

A committed talent (Retail, PTR, Forever) or a glyph in a socket (Mists) can replace a spell that the player knows. Era, Anniversary and Wrath have no source. Evidence: clean room answer 364 for Retail, PTR and Forever, answer 638 for Mists (VERIFIED), unless a line says otherwise.

## The rule

- [ ] One rule (`src/c_api/spell_overrides.rs`) gives the replacing spell to each reader. There is no second list.
- [ ] Sources: the committed talents of the active specialization, and `A_Admin.SetSpellOverride`, which stands for the override of an aura. A staged talent, also a staged choice of the hero tree, changes nothing before the commit.
- [ ] Retail and PTR: the rows of `SpecializationSpells` with `OverridesSpellID` are a source for the active specialization, for example Judgment 20271 → 275779 for Protection. The base and the replacing spell must be known (VERIFIED, answer 364). UNKNOWN: the rows of Forever; its table could not be read.
- [ ] Mists: each glyph in a socket is a source. `data/blizzard/glyphs/mists-overrides.tsv` has the 20 pairs of aura 332. The base must be known; the replacing spell and the spell of the glyph do not become known. The override ends with the glyph.
- [ ] A talent replaces its base only if the player knows the base. INFERRED: the committed talent makes the replacing spell known. A supplied override needs no known spell.
- [ ] A talent that names its own spell as the base, or that has no spell, replaces nothing.
- [ ] The step repeats for the replacing spell. The tenth step gives the original spell.
- [ ] CHOSEN: a supplied override comes before a talent, and a talent before the specialization; between two talents of one base, the lower node wins. Native uses the first added one, except for some scored spells.
- [ ] `C_Spell.GetOverrideSpell(spell, spec, onlyKnown, ignored)`: `onlyKnown` false skips the test of the base; `ignored` is one replacing spell that does not count. CHOSEN: for another specialization than the active one, no talent and no specialization row counts.
- [ ] `C_SpellBook.FindSpellOverrideByID` always uses "only known". It, `FindBaseSpellByID` and `FindFlyoutSlotBySpellID` exist on each client except Wrath (`SpellBookDocumentation.lua`). Mists has no `C_Spell.GetOverrideSpell`.

## Readers

- [ ] An action slot keeps the base spell. `GetActionInfo`, `C_ActionBar.GetSpell`, the texture, the cooldown, the tooltip, the range, the use, the usability and the current state (`C_ActionBar.IsCurrentAction`) of the slot are those of the replacing spell. INFERRED: the range display of `EnterActionButton` too. The check of a slot for a spell (`FindSpellActionButtons`) uses the base.
- [ ] A spell name gives the replacing spell; a numeric ID stays as given ([identifiers](spell-identifier-resolver.md)).
- [ ] `C_SpellBook.FindBaseSpellByID` and `C_Spell.GetBaseSpell` go one step up, from an override to the spell that it replaces (VERIFIED for the first one, answer 279; INFERRED for the second one).
- [ ] A spellbook item: `actionID` is the base, `spellID` the replacing spell. The name, subtext, icon, cooldown, charges and tooltip are those of `spellID` (VERIFIED, answer 547); the power cost and the cast too (INFERRED). The replacing spell of a known base has no own item, also when both spells are known (VERIFIED on Retail and Forever, answers 300, 547 and 701). INFERRED: if the base is not known, the replacing spell has its own item.
- [ ] INFERRED: a cast by name, by ID of the base and from the book casts the replacing spell, on all clients. The test whether `CastSpellByID` may cast reads the given ID, so the ID of the replacing spell casts nothing on Retail.
- [ ] Mists: the action slot and the tooltips of the slot and of the book are those of the replacing spell. INFERRED: `GetSpellBookItemName` and `GetSpellBookItemTexture` too, and the numeric base in `SetSpellByID` and `GetSpellTexture`. `GetSpellBookItemInfo` and the third value of the name keep the base.
- [ ] Numeric base ID (VERIFIED, answer 547): `C_Spell.GetSpellCooldown` and `GetSpellCharges` use the given spell. The first icon of `GetSpellTexture` and the tooltip of `GetSpellByID` are those of the replacing spell; the original icon is the own one. `GetSpellInfo.iconID` is the first icon (`SpellDocumentation.lua`).

## Events

- [ ] An override that starts, changes or ends sends, at the next event processing, `COOLDOWN_VIEWER_SPELL_OVERRIDE_UPDATED(base, replacement or nil)` and `SPELL_UPDATE_ICON(base)` for each base, then one `SPELLS_CHANGED`. The order is VERIFIED (answer 547). INFERRED: `SPELLS_CHANGED` comes with each change; the stock spellbook reads its rows on it. The native trigger is UNKNOWN.
- [ ] Mists has no cooldown viewer event. If an action slot has the base, `ACTIONBAR_SLOT_CHANGED` for each such slot and `ACTIONBAR_UPDATE_COOLDOWN` come first, then the icon event and `SPELLS_CHANGED`. INFERRED: they follow the `GLYPH_*` event, at the next event processing.
- [ ] INFERRED: overrides that exist at login are announced once, at the first event processing: native adds them then too, and each addition sends the events.
- [ ] They come after `TRAIT_CONFIG_UPDATED` of the commit. CHOSEN: the native order of the two groups is UNKNOWN.

## Not done

- The scores of six spells that native compares when two overrides have one base.

## Tests

- `tests/spell_overrides.rs` (Retail, PTR, Forever)
- `tests/mists_windows.rs`: `a_glyph_replaces_a_known_spell_while_a_socket_has_it`, `each_way_to_cast_a_spell_casts_the_one_of_its_glyph`, `a_glyph_override_sends_its_events_when_it_starts_and_when_it_ends`
