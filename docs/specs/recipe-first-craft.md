# Recipe first craft

Retail 12.1.5 consumer: `Blizzard_ProfessionsRecipeSchematicForm.lua:652` (SchematicForm `Init`) calls `C_TradeSkillUI.IsRecipeFirstCraft(recipeID)` to show the first-craft bonus.

## Contract

- One required argument: a number or an unmarked numeric string. The bounds are -2147483648 through 2147483647, inclusive, and the value is truncated after the range check. Negative IDs are accepted, and extra arguments are ignored.
- Nil or missing arguments raise an error with `Usage: local result = C_TradeSkillUI.IsRecipeFirstCraft(recipeID)`. Nonnumeric, NaN, infinite and out-of-range values raise `outside of expected range -2147483648 to 2147483647 - <usage>`. A tainted caller that passes a secret value receives `<usage>. Secret values are only allowed during untainted execution for this argument.` This is the same converter as [GetStateForTab](profession-tab-state-favorite-orders.md), not the integer-overflow diagnostic of [GetRecipeCooldown](recipe-cooldown.md).
- The API returns exactly one Boolean. A recipe without an ability relation, including an unknown ID, returns false, not zero values.
- `GetRecipeInfo().firstCraft` publishes the same predicate. It was previously absent (nil).

## Seams

- **EMULATED:** The simulator does not export SkillLineAbility, the first SpellEffect (types 301, 288, 294, 296) or CraftingData. A catalog recipe stands for a resolved ability with first-craft metadata.
- **INFERRED:** A catalog recipe is eligible until its first successful simulator crafting inventory transaction. Record completion before dispatching bag or result events, so the original schematic refresh hides the label. A failed craft leaves eligibility unchanged; other recipes retain their own completion state.
- **UNKNOWN:** Native eligibility metadata, reward amounts, character/account persistence, packet origin and completion timing. The simulator tracks completion within its current crafting state, not a native quest or knowledge reward.
- The direct query and the `GetRecipeInfo` projection always agree in the simulator. A native client can show a stale projection until the next rebuild.

## Evidence

Handoff `native-evidence-70688/WM88-recipe-first-craft.md` (Retail build 70688). Test: `tests/workarounds_professions.rs::recipe_first_craft_resolves_ability_and_validates_arguments`.

The original Retail and Forever consumer test `tests/auction_chat_consumer_regressions.rs::original_first_craft_label_clears_on_success` crafts Copper Chain Pants and Rough Sharpening Stone, checks their inventory effects and first-craft label, and reselects each recipe.

## PTR registration

VERIFIED: PTR 70493 `Blizzard_ProfessionsTemplates/Blizzard_ProfessionsRecipeSchematicForm.lua:661` consumes this API. The registered contract is the same as Retail WM88, **INFERRED for PTR** pending native R85 evidence. Retail native evidence does not establish PTR parity.

## Forever registration

VERIFIED: Forever 70707 documents the function (`TradeSkillUIDocumentation.lua:971-983`) and the selected `Blizzard_ProfessionsRecipeSchematicForm.lua:661` calls it when a learned recipe opens. The simulator publishes the same contract, **INFERRED for Forever**; native Forever behaviour is not verified.
