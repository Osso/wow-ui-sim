# Recipe list craftable count

`C_TradeSkillUI.GetCraftableCount(recipeSpellID[, recipeLevel])` returns the list quantity (`TradeSkillUIDocumentation.lua:172–184` in Forever 70707 and `:157–169` in Retail 70783). The original `Blizzard_ProfessionsTemplates/Blizzard_ProfessionsRecipeList.lua:245–248,337–344` uses the highest learned recipe when available and displays a positive count. This is not the selected transaction's craft count.

## What it must do

- [ ] For a modeled recipe, sum each required reagent across its default allocations, then return the smallest whole craft quantity allowed by the bags or modeled currency. The count does not depend on the selected transaction.
- [ ] A zero amount hides the count. Distinct reagent supplies display distinct counts when the original recipe list rebuilds.
- **INFERRED** (R88h141): the list uses the simulator's default required allocations. Native handling of bank inventory, alternative quality grades, learning restrictions, cooldowns and the optional recipe level is **UNKNOWN** and not modeled by this contract.

## Tests asserting this spec

- `tests/forever_audit6_consumers.rs`: `recipe_list_displays_two_bag_limited_counts`.
