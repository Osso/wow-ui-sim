# Spell identifier resolver

One reader turns each `spellIdentifier` argument of `C_Spell` and of `C_SpellBook.FindSpellBookSlotForSpell` into a spell ID. Evidence: clean room answers 243 section 4, 285 parts 4 and 5 (Retail 12.1.5, PTR 12.1.7) and 363 (Forever 1.60.1.70707), which corrects 243, and 364 (Retail, PTR and Forever: the override step).

## What it must do

- [ ] VERIFIED (Retail, PTR): a number, a number text or a spell link is the ID as given. No name lookup and no override apply.
- [ ] VERIFIED (Retail, PTR): another text finds a known spell of the player or the pet by name, and then the active override replaces it. A future spell has no name.
- [ ] VERIFIED (PTR, Forever; answer 363): the first entry without a subtext wins. If each entry has one, the higher rank number wins, but an entry that is itself an override of another spell counts only if its base spell is known; if none counts, the first entry is used. An entry that only has an override is not tested. Retail does not have this base rule (VERIFIED, answer 364).
- [ ] VERIFIED (Retail, PTR, Forever; answer 364): the override counts if the player knows it, or if it comes from aura effect 332 or 333. The name reader, `C_Spell.GetOverrideSpell` (default arguments), `C_SpellBook.FindSpellOverrideByID` and an action slot use the same step.
- [ ] `spell_override_observations` holds the accepted result: the value that the native function returns for a request with "only known" = true. The simulator does not test it again.
- [ ] VERIFIED (Retail, PTR): `FindSpellBookSlotForSpell` then searches the book for the base spell. The other `C_SpellBook` functions do not use this reader.
- [ ] VERIFIED (Retail, PTR): `DoesSpellExist` tests the client record of the final ID ([client spell table](client-spell-table.md)), also without a simulator record. INFERRED: the name of an unknown spell gives `false`.
- [ ] VERIFIED (Forever; answer 363): the same reader, then an override step. On every client a name finds only a known spell, also in `DoesSpellExist` (VERIFIED for the Forever code, INFERRED for the other clients: clean-room answer 298).
- [ ] Wrath, Mists, Era and Anniversary use their own list of known names (spec [spell cast times](spell-cast-times.md)) and have no override step.

## Known gaps

- The simulator does not find an override by itself (talents, specialization, traits, `SpellLearnSpell`, auras 332 and 333). The host supplies it.
- The name entry of an override spell that the player did not learn (answer 243 section 4) is not modeled.
- `C_UnitAuras`, `C_ActionBar`, `C_ClickBindings`, `C_MountJournal`, `C_TooltipInfo` and the delves functions still read the host map `spell_id_aliases`.

## Implementation inventory

- `src/c_api/c_spell.rs`: `resolve_spell_identifier`.
- `src/c_api/action_macros/known_spell.rs`: the known names of Retail, PTR and Forever.
- `src/c_api/spell_base.rs`: `player_base_spell`.

## Tests asserting this spec

- `tests/spell_identifier_resolver.rs`
- `tests/c_spell_flyout_probes.rs`
