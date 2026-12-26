# Pet spellbook

The spellbook of the summoned combat pet and the queries that find a pet ability on a bar.

## What it must do

- [x] The rows are part of the one pet state (`SimState.pet`) and go away with the pet. `A_Admin.SetPetSpells(json)` supplies them: an array of `spellId`, `name`, `icon` (file data ID), optional `subtext` and `passive`. It is an error without a summoned pet. `SPELLS_CHANGED` follows.
- [x] `SPELLS_CHANGED` also follows when a pet with abilities arrives or goes away (`PetAbandon`, `SetPet`, `ClearPet`), after the pet events. INFERRED: the spellbook has no other event for its pet tab. UNKNOWN: the native order.
- [x] VERIFIED (`SpellBookDocumentation.lua:53` of Mists and Era, 482 of Retail): `HasPetSpells()` returns the count and a name token, and nothing without pet spells. VERIFIED on Mists (clean-room answer 162): two nils without entries. INFERRED: the token is `DEMON` for a warlock and `PET` for all other classes; the strings `PET_TYPE_DEMON` and `PET_TYPE_PET` are the only ones.
- [x] INFERRED: `PetHasSpellbook()` of Mists, Era and Anniversary is true when the pet book has an entry, also without an action on the pet bar. The vendor calls it only together with `HasPetSpells`.
- [x] Mists, Era and Anniversary: the spellbook globals read the pet rows for the book `"pet"`. VERIFIED on Mists: the kind is `"PETACTION"`, passive spells count, the order is the supplied order, and a slot outside the book gives no values.
- [x] VERIFIED on Mists: the action ID is the packed action, tag in bits 24-29 and ID in the low 24 bits. INFERRED: the tag of an ordinary ability is 1. UNKNOWN on Era and Anniversary: the simulator gives the spell ID.
- [x] VERIFIED on Mists: after the spells come Attack, Follow, Move To, Stay, Assist, Defensive and Passive, and `HasPetSpells` counts them. INFERRED: only with a summoned pet. UNKNOWN on Era: the simulator has no commands in the book.
- [x] `CastSpell(slot, "pet")` does the same as `CastPetAction` on the pet bar slot of that spell, and never casts the player spell with that number.
- [ ] Mists, Era and Anniversary: `CastSpell(slot, "pet")` for an active spell on no pet bar slot (VERIFIED caller: `SpellBookFrame.lua`, Mists 243, Vanilla 191) sends `UNIT_SPELLCAST_SUCCEEDED` with the unit `pet` and starts the cooldown of the spell. During that cooldown it sends `UNIT_SPELLCAST_FAILED`. INFERRED: the cast is instant, and the global cooldown of the player has no part in it. A command or mode on no slot does nothing.
- [x] VERIFIED (`SpellDocumentation.lua:341`): Mists, Era and Anniversary have `C_Spell.GetSpellSubtext`; the spellbook and the pet bar tooltip read it. It gives the subtext of the pet row, then the rank of a class spell of that client (Era, Anniversary), else an empty string.
- [x] VERIFIED (`ActionBarFrameDocumentation.lua` of each client with API documentation): `C_ActionBar.FindPetActionButtons` and `GetPetActionPetBarIndices` return a slot list, or nothing without a match; `HasPetActionButtons` and `HasPetActionPetBarIndices` return a boolean. VERIFIED on Mists: the two player-bar functions find nothing. VERIFIED on Mists and Retail: the comparison uses the mask `0x3FFFFFFF`, commands and modes included, and the pet bar search needs a pet. UNKNOWN on the other clients: the comparison uses the low 24 bits.
- [x] `C_PetInfo.IsPetActionPassive(petActionID)` reads the passive rows of the pet book and the passive slots of the pet bar. VERIFIED (`ActionButtonUtil.lua:319`): the argument is a pet action.
- [x] VERIFIED (`Mists/SpellBookFrame.lua:560`, `Classic/SpellBookFrame.lua:324`): `GetSpellCooldown(slot, bookType)` takes a book slot, for the player book also. An empty slot has no cooldown.
- [ ] `C_SpellBook.IsSpellKnown`, `IsSpellInSpellBook` and `IsSpellKnownOrInSpellBook` read `spellBank`. VERIFIED (`SpellBookDocumentation.lua`): the default is the player bank, and `includeOverrides` of the last two is true by default. INFERRED: the pet bank is the rows of the pet spellbook, passive spells included; an unknown bank has no spells; with `includeOverrides` the override of a spell of the bank counts also. Only Retail, PTR and Forever have override state (`A_Admin.SetSpellBookOverrideObservation`).
- [ ] The globals `IsSpellKnown(spellID, isPet)` and `IsSpellKnownOrOverridesKnown(spellID, isPet)` read the pet rows for a true `isPet`. VERIFIED (`Deprecated_SpellBook.lua:16-26`): the stock wrappers select the pet bank for it.

## Gaps

- UNKNOWN (clean-room question 279 is open): the native result of these queries for a hidden, a future and an inactive-specialization spell, for an unknown bank, and for the two sides of an override. The player bank tests the known spells.
- Mists has no subtext rows for the player spells; the shared rows are those of Retail and are not shown.
- The simulator has no spell list for each pet family; without supplied rows the book is empty.
- The cast of a pet spell from the book uses no focus, needs no target and has no effect on it.
- Mists: `GameTooltip:SetSpellBookItem` and `GetSpellBookItemCooldown` have no data for a command.
- Wrath keeps its own slot records for the pet book.

## Source and tests

- `src/lua_api/globals/real/pet_spell_book.rs`, `src/lua_api/globals/combat_verbs/pet_cast.rs`, `src/lua_api/globals/action_bar_api/pet_actions.rs`, `src/c_api/legacy_spell_book.rs` (Mists), `src/lua_api/globals/real/classic_spellbook.rs` (Era, Anniversary).
- `src/c_api/c_spell_book.rs`, `tests/spell_book_banks.rs` (banks and overrides).
- `tests/classic_pet_spell_book.rs`, `tests/pet_assist_consumer.rs` (Retail), `tests/spell_state_probes.rs`.
