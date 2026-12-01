# Recipe list craftable count

`C_TradeSkillUI.GetCraftableCount(recipeSpellID[, recipeLevel])` returns the list quantity (`TradeSkillUIDocumentation.lua:172–184` in Forever 70707 and `:157–169` in Retail 70783). The original `Blizzard_ProfessionsTemplates/Blizzard_ProfessionsRecipeList.lua:245–248,337–344` uses the highest learned recipe when available and displays a positive count. This is not the selected transaction's craft count.

## What it must do

- [ ] For a modeled recipe, sum each required reagent across its default allocations, then return the smallest whole craft quantity allowed by the bags or modeled currency. The count does not depend on the selected transaction.
- [ ] A zero amount hides the count. Distinct reagent supplies display distinct counts when the original recipe list rebuilds.
- [ ] **INFERRED** (R88h145 and Retail audit 8): on Forever and Retail, a completed bag batch in an active trade-skill session queues one `TRADE_SKILL_LIST_UPDATE` for the next tick. The original controls already handle the bag messages, but the list needs its own event (Forever `Blizzard_ProfessionsCrafting.lua:314–335`, `Blizzard_ProfessionsFrame.lua:148–172`; Retail `:239–255`, `:116–138`; `TradeSkillUIDocumentation.lua` declares the event at Forever `:1363–1377` and Retail `:1358–1368`). A bag-only refresh does not clear the Retail rank tooltip cache. Native bag-to-list event timing is **UNKNOWN**.
- **INFERRED** (R88h141): the list uses the simulator's default required allocations. Native handling of bank inventory, alternative quality grades, learning restrictions, cooldowns and the optional recipe level is **UNKNOWN** and not modeled by this contract.

## Selected recipe bulk controls

- [ ] Publish `canCreateMultiple` as a Boolean on known recipe info (Retail, PTR and Forever `TradeSkillUITypesDocumentation.lua:425`). INFERRED (R88h142): Use the declared default `true` for modeled recipes without an overriding capability; do not derive it from bag contents. The original crafting page independently sets the quantity range and Create All text from the selected transaction's count (`Blizzard_ProfessionsCrafting.lua:631–671`).

## Tests asserting this spec

- `tests/visible_ui_defects.rs`: `retail_professions_show_bulk_controls_for_two_reagent_counts`.

- `tests/forever_audit6_consumers.rs`: `recipe_list_displays_two_bag_limited_counts`.
- `tests/recipe_craftable_bag_refresh.rs` — original Forever and Retail recipe rows and bulk buttons follow 28 → 4 → 20 Copper Bars without a supplied trade-skill event.
