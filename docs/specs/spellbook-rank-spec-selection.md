# Spellbook rank and specialization selection

PTR and WoWForever declare these queries in their pinned `SpellBookDocumentation.lua:651` and `SpecializationInfoDocumentation.lua:364`. Their UI uses them for spellbook filtering and specialization tab availability.

## What it must do

- [ ] PTR: `C_SpellBook.IsSpellBookItemLowRank(slot, bank)` returns the supplied low-rank status of the corresponding modeled player spellbook item. The scenario starts with no low-rank spell IDs; this is not a native rank claim. Unmodeled banks and slots return false as a scenario policy, not a native claim.
- [ ] WoWForever: `C_SpellBook.IsSpellBookItemLowRank(slot, bank)` follows from the player book (native rule VERIFIED by clean-room answer 272):
  - In each tab, spells with the same name are one group. The first spell with the highest `SpellLevels.SpellLevel` is kept. Another spell of the group is low when its level is lower, or when the levels are equal and its ID is lower.
  - The level comes from `data/blizzard/spellbook/wowforever.tsv`; a spell without a record has level 0.
  - A pet bank item is low only when the player book has the same spell ID as a low rank.
  - A slot without a spell gives false. A missing or non-numeric argument and a bank other than 0 and 1 give the usage error.
  - `ShowAllSpellRanks` does not change the result; the stock filter reads it.
- [ ] `C_SpecializationInfo.IsSpecSelectionEnabled(classID)` returns the supplied scenario boolean. On PTR it starts true so the selected specialization tab can be available when the other conditions in `Blizzard_PlayerSpellsFrame.lua:241` permit it. On WoWForever it starts false, so the specialization tab is unavailable and its link does not open the panel. This is not a native eligibility rule.
- [ ] Both queries accept secret numeric arguments only from an untainted caller, as their `AllowedWhenUntainted` declarations require.
- [ ] Publish these queries only on PTR and WoWForever.
- [ ] PTR: `A_Admin.SetSpellBookItemLowRank(spellID, lowRank)` sets or clears a supplied spell flag; `A_Admin.SetSpecSelectionEnabled(enabled)` sets the scenario boolean.

## How it works

- [Spellbook architecture](../lua-api.md)

## Implementation inventory

- `src/lua_api/globals/admin.rs` — scenario setters.
- `crates/sim-base/src/lua_api/state/sim_state.rs`, `src/lua_api/talent_state.rs` — per-session inputs.
- `src/c_api/c_spell_book.rs`, `src/c_api/c_spec.rs` — query producers.
- `crates/sim-combat/src/c_api/c_spell_book/low_rank.rs` — low ranks of WoWForever.

## Tests asserting this spec

- `tests/test_keybindings_spellbook_talents.rs` — supplied observations and original specialization tab.
- `tests/forever_low_rank_spells.rs`, `tests/forever_visible_ui_53.rs` — WoWForever rule and the original book.

## Known gaps (current cycle)

- [ ] WoWForever: the native client tests the ID of an active override against the list of base IDs. The simulator tests the base ID.
- [ ] WoWForever: the order of the book items is INFERRED. It decides which of two spells with equal highest levels is kept. A future rank counts like a known one (VERIFIED, clean room answers 272 and 705); by default the book has none.
- [ ] Original spellbook consumer RED/GREEN and all profile gates remain unverified.

## Out of scope

Native rank acquisition, selection eligibility policy, and other missing UI APIs.
