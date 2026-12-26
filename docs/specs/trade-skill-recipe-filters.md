# Trade Skill Recipe Filters

`C_TradeSkillUI` recipe-list filters used by the mainline Professions filter
helpers in `Blizzard_ProfessionsTemplates/Blizzard_Professions.lua`
(`Professions.SetDefaultFilters`, `IsUsingDefaultFilters`,
`GetCurrentFilterSet`, `ApplyfilterSet`, `InitFilterMenu`).

## Profiles

Retail, PTR and Forever. Other profiles keep only the name search
(`SetRecipeItemNameFilter`, `GetRecipeItemNameFilter`) and
`GetFilteredRecipeIDs`.

## Behaviour

- `GetFilteredRecipeIDs` returns catalogue recipe IDs, in catalogue order, that
  pass every active filter:
  - name search (case-insensitive substring);
  - `GetShowLearned` / `GetShowUnlearned` by the recipe's learned state, which
    is `GetRecipeInfo(id).learned`. The character starts with each recipe of the
    catalogue. `A_Admin.LearnRecipe(id)`, `UnlearnRecipe(id)` and
    `ClearKnownRecipes()` change the state. INFERRED: a change requests the
    list update below, and a learned recipe sends `NEW_RECIPE_LEARNED(id)`;
    the native order of the two is UNKNOWN;
  - **INFERRED (Retail and Forever audits 33):** when `GetOnlyShowMakeableRecipes`
    is true, keep only recipes whose current `GetCraftableCount` is positive.
    Use the same default required allocations and bag/currency availability as
    [recipe list craftable count](recipe-list-craftable-count.md). A static
    catalog craftable flag does not establish current material availability;
  - **INFERRED (Retail and Forever audit 39):** when `GetOnlyShowFirstCraftRecipes`
    is true, keep only recipes that pass the existing `IsRecipeFirstCraft`
    completion predicate. A successfully crafted recipe disappears; clearing
    the filter restores it without resetting completion.
  - INFERRED: when `GetOnlyShowSkillUpRecipes` is true, keep only recipes that
    are not Trivial and whose line can rise (`canSkillUp`).
  - `SetRecipeCategoryFilter(categoryID, filtered)` hides that category;
  - `SetRecipeItemLevelFilter(min, max)` keeps recipes whose item level is in
    the inclusive range; `(0, 0)` clears the range.
- Filter setters and clears request a shared `TRADE_SKILL_LIST_UPDATE` only
  when their stored state changes. Requests coalesce until a later update tick
  drains one event; setters do not dispatch it synchronously. Changes made by
  listeners during a drain remain pending for a later tick. The tick boundary
  is a simulator choice; native timing beyond deferred delivery is unknown.
  Retail 12.1.5 build 70688 static evidence establishes this behavior for the
  traced source, category, inventory-slot, learned and skill/makeable filters.
  Applying it to the other modeled filters and profiles is a simulator default;
  their native notification behavior is not established.
- `SetRecipeSourceTypeFilter(index, filtered)` and
  `IsRecipeSourceTypeFiltered(index)` track filtered source indices.
  `GetSourceTypeFilter` / `SetSourceTypeFilter` expose them as a bitmask where
  bit `index - 1` means filtered.
- **INFERRED (Forever audit 34):** slot indices are compact, one-based and
  ordered by inventory type from the modeled recipe output items. The list is
  independent of search and other filters. Names use the existing localized
  equip-location strings. A filtered slot excludes matching recipes; outputs
  without a supported equip location remain visible. `exclusive` shows only
  the specified equipment slot when `shown` is true. Out-of-range name
  lookups raise an error. **UNKNOWN:** native grouping, ordering and handling
  of non-equippable outputs.
- `AreAnyInventorySlotsFiltered` and `AnyRecipeCategoriesFiltered` report
  whether any slot or category filter is set.

## Defaults

Before the UI applies `Professions.SetDefaultFilters`: learned shown,
unlearned hidden, all other filters off. This keeps the pre-existing
learned-only list; native startup defaults are UNKNOWN (INFERRED).

## Tests asserting this spec

- `tests/recipe_craftable_bag_refresh.rs`:
  `original_recipe_row_follows_the_learned_state` (Retail and Forever).
- `tests/recipe_craftable_bag_refresh.rs`: original Have Materials menu clicks
  with empty bags, 28 Copper Bars and 20 Rough Stones. Check filtered IDs,
  visible recipe rows and the original search control on Retail and Forever.
- **VERIFIED (selected source):** Retail `Blizzard_ProfessionsTemplates/Blizzard_Professions.lua:840,1279–1281`
  consumes the filter; Forever uses `:847,1250–1252` through the Camelot override
  `Camelot/Blizzard_Professions.lua:9,16–20`, selected by the template TOC.
  **UNKNOWN:** native inclusion of recipes with no mandatory reagents,
  alternative quality allocations, bank inventory and special reagents.

- `tests/recipe_craftable_bag_refresh.rs`: original Slots submenu choices and
  recipe rows for Copper Chain Pants and Fel Iron Plate Gloves; search and
  non-equippable output controls, Check All and Uncheck All.
- **VERIFIED:** selected Forever `Blizzard_ProfessionsTemplates/Blizzard_Professions.lua:1275–1292`
  and Retail `:1235–1239,1294–1304` consume these slot APIs. The pinned
  `TradeSkillUIDocumentation.lua` files do not declare the slot APIs.

- `tests/auction_chat_consumer_regressions.rs`: complete Copper Chain Pants or
  Rough Sharpening Stone using the original Create button; toggle the Retail
  First Craft Bonus menu, check the list IDs and visible rows, and clear the filter.
  Forever's selected Camelot SetupFilterMenu omits the checkbox; its tests
  supply the existing filter flag through its API and check the original list.
  VERIFIED selected consumer: Retail `Blizzard_ProfessionsTemplates/Blizzard_Professions.lua:840,1274–1275`;
  Forever `:847,1244–1245`. The pinned documentation declares
  `IsRecipeFirstCraft` (Retail `TradeSkillUIDocumentation.lua:956`; Forever `:971`).
  UNKNOWN: native eligibility of these legacy recipes and persistence scope.

## Known gaps

- Source-type filters never exclude a recipe: the catalogue has no recipe source data.
