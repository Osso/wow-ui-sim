# Trade-skill operation observations and requests

INFERRED: Retail and Forever expose profession-operation previews, recraft targeting, submitted craft requests and respec decisions from supplied scenario state. They do not simulate server-side profession outcomes.

## Declarations

VERIFIED: `Blizzard_APIDocumentationGenerated/TradeSkillUIDocumentation.lua` in the pinned Retail and Forever caches declares the following functions. `TradeSkillUITypesDocumentation.lua:158–191,337–359` declares the operation and bonus-stat records in both profiles.

| Function | Retail line | Forever line |
|---|---:|---:|
| CancelProfessionRespec | 26 | 41 |
| CheckRespecNPC | 30 | 45 |
| ConfirmProfessionRespec | 43 | 58 |
| CraftEnchant | 47 | 62 |
| CraftSalvage | 76 | 91 |
| DoesRecraftingRecipeAcceptItem | 90 | 105 |
| GetCraftingOperationInfo | 173 | 188 |
| GetCraftingOperationInfoForOrder | 191 | 206 |
| GetGatheringOperationInfo | 288 | 303 |
| RecraftRecipe | 1113 | 1128 |
| RecraftRecipeForOrder | 1131 | 1146 |

## What it must do

- [x] INFERRED: `A_Admin.SetCraftingOperationInfo(recipeID, allocations, itemGUID, applyConcentration, info)` and `SetCraftingOrderOperationInfo(recipeID, allocations, orderID, applyConcentration, info)` supply or remove (nil) exactly one preview. Queries preserve allocation identity, order ID versus item GUID, and concentration choice. Missing previews return nil; each preview returns fresh records including supplied bonus stats. The original schematic form may retry without concentration.
- [x] INFERRED: `A_Admin.SetGatheringOperationInfo(recipeID, info)` supplies or removes a gathering preview for one recipe; the original schematic form chooses gathering independently of crafting previews.
- [x] INFERRED: `DoesRecraftingRecipeAcceptItem` resolves the current bag item identity and checks the recipe-specific supplied recraft target list. An absent item or target association does not match.
- [x] INFERRED: enchant, salvage and recraft submissions retain the selected recipe/target, allocations, nullable concentration, and removed modifications. Enchant checks learned recipe and supplied target eligibility; salvage checks supplied item eligibility and available stack count; personal recraft checks the item's learned original recipe and eligibility. Accepted requests remain pending for a supplied server result.
- [x] INFERRED: `A_Admin.SetRecraftOrderTarget(orderID, itemGUID)` supplies a crafter's incoming order target (nil removes it). An accepted order recraft must name that order and its exact item GUID, and retain supplied allocations and modifications.
- [x] INFERRED: `A_Admin.SetProfessionRespecContext(configID, nearby)` supplies a pending NPC interaction (nil clears it). Only a nearby context can be confirmed; cancel releases a pending context. Decisions retain the affected config ID, without fabricating refunded ranks or currency.

## Implementation inventory

- `src/c_api/c_trade_skill_operations.rs`: operation records and lookup keys.
- `src/c_api/c_trade_skill_submissions.rs`: request eligibility, pending submissions and respec context.
- `src/c_api/c_trade_skill_targeting.rs`: recipe target inputs shared with the existing flyout model.

## Tests asserting this spec

- `tests/api_gaps38_recraft_learned.rs`: original recipe schematic, transaction, popup, order view and item context consumers; shared Forever scenarios.

## Out of scope

UNKNOWN: native operation formula, bonus stat source, allocation canonicalization, range/authorization checks, secret arguments, precise submission rejection/error conventions, equipped-item GUID support, repeated casts and the timing of server acknowledgments. Craft results, refund amounts and specialization resets require server observations; this slice does not synthesize them.
