# Pet spellbook

The spellbook of the summoned combat pet and the queries that find a pet ability on a bar.

## What it must do

- [x] The rows are part of the one pet state (`SimState.pet`) and go away with the pet. `A_Admin.SetPetSpells(json)` supplies them: an array of `spellId`, `name`, `icon` (file data ID), optional `subtext` and `passive`. It is an error without a summoned pet. `SPELLS_CHANGED` follows.
- [x] VERIFIED (`SpellBookDocumentation.lua:53` of Mists and Era, 482 of Retail): `HasPetSpells()` returns the count and a name token, and nothing without pet spells. INFERRED: the token is `DEMON` for a warlock and `PET` for all other classes; the strings `PET_TYPE_DEMON` and `PET_TYPE_PET` are the only ones.
- [x] Mists, Era and Anniversary: the spellbook globals read the pet rows for the book `"pet"`. INFERRED: the kind is `"PETACTION"`, the action ID is the spell ID, passive spells count and the order is the supplied order.
- [x] `CastSpell(slot, "pet")` does the same as `CastPetAction` on the pet bar slot of that spell, and never casts the player spell with that number.
- [x] VERIFIED (`SpellDocumentation.lua:341`): Mists, Era and Anniversary have `C_Spell.GetSpellSubtext`; the spellbook and the pet bar tooltip read it. It gives the subtext of the pet row, then the rank of a class spell of that client (Era, Anniversary), else an empty string.
- [x] VERIFIED (`ActionBarFrameDocumentation.lua` of each client with API documentation): `C_ActionBar.FindPetActionButtons` and `GetPetActionPetBarIndices` return a slot list, or nothing without a match; `HasPetActionButtons` and `HasPetActionPetBarIndices` return a boolean. INFERRED: the comparison uses the low 24 bits of the action.

## Gaps

- Mists has no subtext rows for the player spells; the shared rows are those of Retail and are not shown.
- The simulator has no spell list for each pet family; without supplied rows the book is empty.
- A pet spell that is on no pet bar slot cannot be cast from the book.
- Wrath keeps its own slot records for the pet book.

## Source and tests

- `src/lua_api/globals/real/pet_spell_book.rs`, `src/lua_api/globals/action_bar_api/pet_actions.rs`, `src/c_api/legacy_spell_book.rs` (Mists), `src/lua_api/globals/real/classic_spellbook.rs` (Era, Anniversary).
- `tests/classic_pet_spell_book.rs`, `tests/pet_assist_consumer.rs` (Retail), `tests/spell_state_probes.rs`.
