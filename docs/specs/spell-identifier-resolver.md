# Spell identifier resolver

One reader turns each `spellIdentifier` argument of `C_Spell` and of `C_SpellBook.FindSpellBookSlotForSpell` into a spell ID. Evidence: clean room answers 243 section 4 and 285 parts 4 and 5 (Retail 12.1.5, PTR 12.1.7).

## What it must do

- [ ] VERIFIED (Retail, PTR): a number, a number text or a spell link is the ID as given. No name lookup and no override apply.
- [ ] VERIFIED (Retail, PTR): another text finds a known spell of the player or the pet by name, and then the active override replaces it. A future spell has no name.
- [ ] VERIFIED (PTR, Forever): when each entry of the name has a subtext, an entry with an active override must also have a known override; if none passes, the first entry is used. INFERRED: the set is the known-spell set.
- [ ] VERIFIED (Retail, PTR): `FindSpellBookSlotForSpell` then searches the book for the base spell. The other `C_SpellBook` functions do not use this reader.
- [ ] VERIFIED (Retail, PTR): `DoesSpellExist` tests the client record of the final ID ([client spell table](client-spell-table.md)), also without a simulator record. INFERRED: the name of an unknown spell gives `false`.
- [ ] INFERRED (Forever): the same reader and override step. On every client a name finds only a known spell, also in `DoesSpellExist` (VERIFIED for the Forever code, INFERRED for the other clients: clean-room answer 298).
- [ ] Wrath, Mists, Era and Anniversary use their own list of known names (spec [spell cast times](spell-cast-times.md)) and have no override step.

## Known gaps

- The name entry of an override spell that the player did not learn (answer 243 section 4) is not modeled.
- `C_UnitAuras`, `C_ActionBar`, `C_ClickBindings`, `C_MountJournal`, `C_TooltipInfo` and the delves functions still read the host map `spell_id_aliases`.

## Implementation inventory

- `src/c_api/c_spell.rs`: `resolve_spell_identifier`.
- `src/c_api/action_macros/known_spell.rs`: the known names of Retail, PTR and Forever.
- `src/c_api/spell_base.rs`: `player_base_spell`.

## Tests asserting this spec

- `tests/spell_identifier_resolver.rs`
- `tests/c_spell_flyout_probes.rs`
