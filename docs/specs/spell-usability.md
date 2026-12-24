# Spell and action usability

The queries `IsUsableSpell`, `C_Spell.IsSpellUsable`, `C_SpellBook.IsSpellBookItemUsable`, `IsUsableAction` and `C_ActionBar.IsUsableAction` use one rule. They return `(isUsable, insufficientPower)`. Evidence: clean room answer 181.

## What it must do

- [ ] Return `(false,false)` for a spell that is not eligible, `(true,false)` for an eligible spell with enough power and `(false,true)` for an eligible spell without enough power. Check power only after eligibility. Order: VERIFIED on Retail and Mists.
- [ ] Eligible: the player knows the spell (learned, in the class catalogue, or a pet spell) and no supplied reagent is short (Retail, PTR, Forever; INFERRED). The knowledge requirement is a simulator rule; a universal native requirement is UNKNOWN.
- [ ] Power: a current pool holds less than the lowest price of an applicable cost. A power type without a pool (Holy Power) is never short.
- [ ] A running spell, category or global cooldown does not change the result. INFERRED on Retail and Mists; PTR and Forever follow Retail.
- [ ] Era, Anniversary and Wrath use the same rule. Native behaviour is UNKNOWN; INFERRED from vendor code: `ActionButton.lua` draws the result as icon color and the cooldown as a separate sweep, and the Wrath spell book grays an icon only for a disabled cooldown record.
- [ ] A [supplied classification](action-usability-supplied.md) replaces the rule.
- [ ] An action slot with a spell has the result of that spell. A passive or off-spec spell book item is `(false,false)`.

## Known gaps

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

## Tests asserting this spec

- `tests/spell_usable.rs`
- `tests/spell_state_probes.rs`, `tests/c_spell_probes.rs`, `tests/spellbook_catalog_projections.rs`
