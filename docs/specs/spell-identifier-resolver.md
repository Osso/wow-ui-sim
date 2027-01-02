# Spell identifier resolver

One reader turns each `spellIdentifier` argument of `C_Spell` and of `C_SpellBook.FindSpellBookSlotForSpell` into a spell ID. Evidence: clean room answers 243 section 4, 285 parts 4 and 5 (Retail 12.1.5, PTR 12.1.7) and 363 (Forever 1.60.1.70707), which corrects 243, and 364 (Retail, PTR and Forever: the override step).

## What it must do

- [ ] VERIFIED (Retail, PTR): a number, a number text or a spell link is the ID as given. No name lookup and no override apply.
- [ ] VERIFIED (Retail, PTR, Forever, Mists; clean room answer 347 part 3; UNKNOWN on Era and Anniversary): a number is truncated toward zero to a signed 32-bit integer, without a range test and without an error. NaN, an infinity and each number that does not fit are -2147483648, thus no spell. A number text is the same (INFERRED but on Retail). A secret number that a function accepts is converted in the same way (INFERRED).
- [ ] VERIFIED (Retail, PTR, Forever, Mists): `IsSelfBuff`, `IsPriorityAura`, `IsExternalDefensive`, `CancelSpellByID`, `GetItemModifiedAppearancesApplied` and `GetVisibilityInfo` have another reader. It truncates too, but NaN, an infinity and a number outside -2147483648 to 2147483647 are an error with the text of `number-argument-errors.md`. A text that is no number is an error, not a name (VERIFIED on Retail).
- [ ] `IsPriorityAura` is true if `SpellMisc.Attributes_14` of the spell has the mask 256; ID 0 and a spell without a record give false. VERIFIED on Retail, PTR, Forever and Mists (clean room answer 496), INFERRED on Wrath, Era and Anniversary. `tools/gen_priority_auras.py` writes `data/blizzard/priority_auras.tsv`; Mists and Wrath have no such spell.
- [ ] VERIFIED (Retail, PTR, Forever; UNKNOWN on the others): an `itemInfo` of `C_Item` has the first conversion.
- [ ] VERIFIED (Retail, PTR): another text finds a known spell of the player or the pet by name, and then the active override replaces it. A future spell has no name.
- [ ] VERIFIED (PTR, Forever; answer 363): the first entry without a subtext wins. If each entry has one, the higher rank number wins, but an entry that is itself an override of another spell counts only if its base spell is known; if none counts, the first entry is used. An entry that only has an override is not tested. Retail does not have this base rule (VERIFIED, answer 364).
- [ ] VERIFIED (Retail, PTR, Forever; answer 364): the override counts if the player knows it, or if it comes from aura effect 332 or 333. The name reader, `C_Spell.GetOverrideSpell` (default arguments), `C_SpellBook.FindSpellOverrideByID` and an action slot use the same step.
- [ ] The override of a known name comes from the [spell overrides](spell-overrides.md) with "only known" = true.
- [ ] VERIFIED (Retail, PTR): `FindSpellBookSlotForSpell` then searches the book for the base spell. The other `C_SpellBook` functions do not use this reader.
- [ ] VERIFIED (Retail, PTR): `DoesSpellExist` tests the client record of the final ID ([client spell table](client-spell-table.md)), also without a simulator record. INFERRED: the name of an unknown spell gives `false`.
- [ ] VERIFIED (Forever; answer 363): the same reader, then an override step. On every client a name finds only a known spell, also in `DoesSpellExist` (VERIFIED for the Forever code, INFERRED for the other clients: clean-room answer 298).
- [ ] Wrath, Mists, Era and Anniversary use their own list of known names (spec [spell cast times](spell-cast-times.md)) and have no override step; on Mists a glyph can [replace](spell-overrides.md) the found spell.

## Known gaps

- `GetBaseSpell` and the override arguments of `GetOverrideSpell` have their own strict number test. `C_Transmog`, `C_TransmogCollection` and `C_ItemSocketInfo` have their own item readers.
- The simulator does not find an override by itself (talents, specialization, traits, `SpellLearnSpell`, auras 332 and 333). The host supplies it.
- The name entry of an override spell that the player did not learn (answer 243 section 4) is not modeled.
- `C_UnitAuras`, `C_ActionBar`, `C_ClickBindings`, `C_MountJournal`, `C_TooltipInfo` and the delves functions still read the host map `spell_id_aliases`.

## Implementation inventory

- `src/c_api/c_spell.rs`: `resolve_spell_identifier`, `read_plain_spell_id`.
- `src/c_api/helpers.rs`: `truncate_to_int32`, `read_plain_id_argument`.
- `src/c_api/item_spell/c_item.rs`: `parse_item_id_from_val`.
- `crates/sim-base/src/c_api/action_macros/known_spell.rs`: the known names of Retail, PTR and Forever.
- `src/c_api/spell_base.rs`: `player_base_spell`.

## Tests asserting this spec

- `tests/spell_identifier_resolver.rs`
- `tests/number_ids.rs`
- `tests/c_spell_flyout_probes.rs`
