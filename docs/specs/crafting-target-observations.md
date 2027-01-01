# Crafting target observations

VERIFIED: Retail and Forever `Blizzard_APIDocumentationGenerated/TradeSkillUIDocumentation.lua` declare the ten `C_TradeSkillUI` functions below. INFERRED: the simulator uses supplied crafting eligibility, reagent observations and current carried bag items rather than guessing recipe or server data.

## What it must do

- [ ] INFERRED: `GetOriginalCraftRecipeID(guid)` returns the observed recipe and optional skill-line ability; both return nil for an unknown item. `A_Admin.SetOriginalCraftRecipe(guid, recipeID, skillLineAbilityID?)` replaces that association.
- [ ] INFERRED: `GetRecraftItems(recipeID?)` returns the specified recipe's eligible GUIDs, or the union when the recipe is omitted. `A_Admin.SetRecraftEligibleItems(recipeID, guids)` replaces the list.
- [ ] INFERRED: `GetEnchantItems(recipeID, craftingReagents?)` returns the GUIDs supplied by `A_Admin.SetEnchantEligibleItems(recipeID, craftingReagents?, guids)` for that recipe and allocation.
- [ ] INFERRED: `GetHideUnownedFlags(recipeID)` returns the two independent flags supplied by `A_Admin.SetRecipeHideUnownedFlags(recipeID, cannotModify, alwaysShow)`.
- [ ] INFERRED: `GetSalvagableItemIDs(recipeID)` reads `A_Admin.SetRecipeSalvageItems(recipeID, itemIDs)`. `GetCraftingTargetItems(itemIDs)` projects matching current carried stacks, each with item ID, GUID, optional hyperlink and quantity, without fabricating owned items.
- [ ] INFERRED: `GetReagentSlotStatus(slotID, recipeID, abilityID)` reads `A_Admin.SetCraftingReagentSlotStatus(slotID, recipeID, abilityID, locked, reason)`.
- [ ] INFERRED: `GetReagentDifficultyText(index, craftingReagents)` and `GetCraftingReagentBonusText(recipeID, index, craftingReagents, allocationGUID?)` read matching observations from `A_Admin.SetCraftingReagentDifficulty(index, craftingReagents, text)` and `A_Admin.SetCraftingReagentBonus(recipeID, index, craftingReagents, allocationGUID?, texts)`.
- [ ] INFERRED: `IsRecraftReagentValid(guid, reagent)` reads `A_Admin.SetRecraftReagentValidity(guid, reagent, valid)`.

Absent observations yield empty lists/text, false flags and no original identity. An unobserved reagent conversion is not considered valid. These are scenario defaults, not native empty-state requirements.

## Implementation inventory

- `src/c_api/c_trade_skill_targeting.rs`: supplied observations and carried target projection.
- `src/c_api/crafting_reagents.rs`: crafting input state.
- `crates/sim-items/src/c_api/c_trade_skill_modifications.rs`: original recipe association.

## Tests asserting this spec

- `tests/api_gaps38_recraft_learned.rs`: original selected ProfessionsTemplates flyouts, reagent tooltip, slot status and recraft transition; shared Forever contract.

## Known gaps

- [ ] UNKNOWN: native eligibility calculation, ordering, allocation equivalence, bank/equipment inclusion, argument coercion and secrecy behavior.

## Out of scope

- Performing enchantment, salvage or recraft operations, which require separate execution and inventory mutation models.
