# Spell and action usability

The queries `IsUsableSpell`, `C_Spell.IsSpellUsable`, `C_SpellBook.IsSpellBookItemUsable`, `IsUsableAction` and `C_ActionBar.IsUsableAction` use one rule. They return `(isUsable, insufficientPower)`. Evidence: clean room answer 181.

## What it must do

- [ ] Return `(false,false)` for a spell that is not eligible, `(true,false)` for an eligible spell with enough power and `(false,true)` for an eligible spell without enough power. Check power only after eligibility. Order: VERIFIED on Retail and Mists.
- [ ] Eligible: the player knows the spell (learned, a pet spell, or, on Retail, PTR, Forever and Mists, in the class catalogue) and no supplied reagent is short (Retail, PTR, Forever; INFERRED). The knowledge requirement is a simulator rule; a universal native requirement is UNKNOWN.
- [ ] Power: a current pool holds less than the lowest price of an applicable cost. A power type without a pool (Holy Power) is never short.
- [ ] A running spell, category or global cooldown does not change the result. INFERRED on Retail and Mists; PTR and Forever follow Retail.
- [ ] Era, Anniversary and Wrath use the same rule. Native behaviour is UNKNOWN; INFERRED from vendor code: `ActionButton.lua` draws the result as icon color and the cooldown as a separate sweep, and the Wrath spell book grays an icon only for a disabled cooldown record.
- [ ] A [supplied classification](action-usability-supplied.md) replaces the rule.
- [ ] An action slot with a spell has the result of that spell. A passive or off-spec spell book item is `(false,false)`.

## Seeded class spells and action bar

A spell that the user places on the bar without knowing it is unusable (INFERRED).

- [ ] Change of class, race, level or specialization: the known spells and the seeded bar follow the class data of the client. A bar that the user changed stays.
- [ ] Each spell on the seeded bar is known.
- [ ] Wrath: known spells are `data/spellbook/wrath.tsv`. Era and Anniversary: known spells are the class trainer spells of the level, `data/class_trainers/era.tsv`. No Retail catalogue.
- [ ] Retail, PTR, Forever: a class other than paladin gets the active spells of its class tab. The paladin keeps the authored bar.

## Known gaps

- Era and Anniversary: the trainer table has no starting abilities (no spellbook table), so they are not known.
- Mists: the repository has no class spell data. The bar and the catalogue are those of the Retail paladin for every class.
- Forever paladin: the bar and the catalogue are those of the Retail paladin.

No simulator state per spell exists for these native conditions, so they do not change the result:

- Stance and form, combat, target, death, silence and loss of control.
- Reagents on Mists, Wrath, Era and Anniversary (no reagent input).
- Mists: a cooldown record with the disabled flag makes a spell unusable (VERIFIED). The simulator has no such flag.
- `IsUsableSpell` accepts a spell ID only, not a name or a book slot. `C_Spell.IsSpellUsable` does not accept a name.
- Pet spell costs use the pools of the player. Pet book items and the pet action bar do not use this rule.
- No event announces a change of the result. The client must query again.

## Implementation inventory

- `src/c_api/action_usability.rs` — the rule.
- `src/c_api/spell_affordability.rs` — the power check, shared with the cast refusal.
- `src/lua_api/state/class_kit.rs` — known spells and seeded bar of the class.

## Tests asserting this spec

- `tests/spell_usable.rs`
- `tests/spell_state_probes.rs`, `tests/c_spell_probes.rs`, `tests/spellbook_catalog_projections.rs`
