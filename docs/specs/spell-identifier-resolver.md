# Spell identifier resolver

One reader turns each `spellIdentifier` argument of `C_Spell` and of `C_SpellBook.FindSpellBookSlotForSpell` into a spell ID. Evidence: clean room answers 243 section 4 and 285 parts 4 and 5 (Retail 12.1.5, PTR 12.1.7).

## What it must do

- [ ] VERIFIED (Retail, PTR): a number, a number text or a spell link is the ID as given. No name lookup and no override apply.
- [ ] VERIFIED (Retail, PTR, Forever, Mists; clean room answer 347 part 3; UNKNOWN on Era and Anniversary): a number is truncated toward zero to a signed 32-bit integer, without a range test and without an error. NaN, an infinity and each number that does not fit are -2147483648, thus no spell. A number text is the same (INFERRED but on Retail). A secret number that a function accepts is converted in the same way (INFERRED).
- [ ] VERIFIED (Retail, PTR, Forever, Mists): `IsSelfBuff`, `IsPriorityAura`, `IsExternalDefensive`, `CancelSpellByID`, `GetItemModifiedAppearancesApplied` and `GetVisibilityInfo` have another reader. It truncates too, but NaN, an infinity and a number outside -2147483648 to 2147483647 are a usage error, with the range after the usage. A text that is no number is an error, not a name (VERIFIED on Retail).
- [ ] VERIFIED (Retail, PTR, Forever; UNKNOWN on the others): an `itemInfo` of `C_Item` has the first conversion.
- [ ] VERIFIED (Retail, PTR): another text finds a known spell of the player or the pet by name, and then the active override replaces it. A future spell has no name.
- [ ] VERIFIED (PTR, Forever): when each entry of the name has a subtext, an entry with an active override must also have a known override; if none passes, the first entry is used. INFERRED: the set is the known-spell set.
- [ ] VERIFIED (Retail, PTR): `FindSpellBookSlotForSpell` then searches the book for the base spell. The other `C_SpellBook` functions do not use this reader.
- [ ] VERIFIED (Retail, PTR): `DoesSpellExist` tests the client record of the final ID ([client spell table](client-spell-table.md)), also without a simulator record. INFERRED: the name of an unknown spell gives `false`.
- [ ] INFERRED (Forever): the same reader and override step. On every client a name finds only a known spell, also in `DoesSpellExist` (VERIFIED for the Forever code, INFERRED for the other clients: clean-room answer 298).
- [ ] Wrath, Mists, Era and Anniversary use their own list of known names (spec [spell cast times](spell-cast-times.md)) and have no override step.

## Known gaps

- `GetVisibilityInfo` puts the range before the usage in its error, as the other signed readers of the simulator do. `IsPriorityAura` of the Classic clients reads no argument.
- `GetBaseSpell` and the override arguments of `GetOverrideSpell` have their own strict number test. `C_Transmog`, `C_TransmogCollection` and `C_ItemSocketInfo` have their own item readers.
- The name entry of an override spell that the player did not learn (answer 243 section 4) is not modeled.
- `C_UnitAuras`, `C_ActionBar`, `C_ClickBindings`, `C_MountJournal`, `C_TooltipInfo` and the delves functions still read the host map `spell_id_aliases`.

## Implementation inventory

- `src/c_api/c_spell.rs`: `resolve_spell_identifier`, `read_plain_spell_id`.
- `src/c_api/helpers.rs`: `truncate_to_int32`, `read_plain_id_argument`.
- `src/c_api/item_spell/c_item.rs`: `parse_item_id_from_val`.
- `src/c_api/action_macros/known_spell.rs`: the known names of Retail, PTR and Forever.
- `src/c_api/spell_base.rs`: `player_base_spell`.

## Tests asserting this spec

- `tests/spell_identifier_resolver.rs`
- `tests/number_ids.rs`
- `tests/c_spell_flyout_probes.rs`
