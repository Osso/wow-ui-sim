# Recipe source text

Retail, PTR, and Forever expose `C_TradeSkillUI.GetRecipeSourceText(recipeID)` to the
Professions recipe form (`Blizzard_ProfessionsRecipeSchematicForm.lua`). The cached Forever
consumer calls it at lines 637-639. The text and the
source type come from the table `SourceInfo` (INFERRED for the text). Forever has no such table
(VERIFIED, wago.tools build 1.60.1.70707).

## What it must do

- [x] Read the current host-supplied text for the requested recipe ID.
- [x] Without a supplied text, return the text of the table; nil without a record.
- [x] A record of the other faction does not apply (INFERRED).
- [x] `C_TradeSkillUI.IsAnyRecipeFromSource(n)` tests the recipes of the open window, before the filters of the player, for the source type n - 1. A bad argument raises an error. VERIFIED on Retail (answer 656, Q4), UNKNOWN on PTR.
- [x] `SetRecipeSourceTypeFilter(n, true)` hides the recipes of that source (INFERRED). A recipe without a source stays.
- [x] Keep separate recipe IDs independent and reflect host removal.

Argument error and secrecy behavior are not native-verified by this contract.

## Implementation inventory

- `crates/sim-items/src/c_api/c_trade_skill_source.rs` — queries.
- `data/blizzard/recipe_sources/{retail,ptr}.tsv` — from `tools/gen_recipe_sources.py`.
- `crates/sim-base/src/lua_api/state/sim_state.rs` — supplied per-recipe text.

## Tests asserting this spec

- `tests/recipe_source_text.rs` — supplied records, missing records and removal, including Forever.
- `tests/blizzard_professions_templates_loads.rs` — Retail/PTR/Forever original recipe form and tooltip consumer.

- `tests/professions_api.rs::stock_source_filter_lists_and_hides_the_recipes_of_a_source`

## Known gaps (current cycle)

- [ ] The Forever original-professions consumer test is enabled by the R39.2 `ReagentsFromBankAllowed` contract; its targeted result is pending.

## Out of scope

Localization.
