# Crafting quality projections

Retail and Forever return scalar crafting/reagent quality from the same item records that back the structured quality getters. `GetQualitiesForRecipe` returns sorted quality IDs from the recipe's supplied quality variants, or nil when no variants exist. `A_Admin.SetCraftingQualityRecord(kind, id, qualityIDOrNil, json)` supplies a `CraftingQualityInfo` record: kind is `crafted` or `reagent` for an item ID and nil quality ID, or `recipe` for a recipe ID and positive quality ID. `json` uses camel-case field names matching the structured result. The quality is independent of ordinary item rarity.

`GetProfessionInfoBySkillLineID` projects the existing profession catalog; `IsRecipeProfessionLearned` checks the recipe's profession and the modeled unlearned-profession set, not individual recipe knowledge.

INFERRED best-guess semantics from [crafted quality](https://warcraft.wiki.gg/wiki/API_C_TradeSkillUI.GetItemCraftedQualityByItemInfo), [recipe qualities](https://warcraft.wiki.gg/wiki/API_C_TradeSkillUI.GetQualitiesForRecipe), pinned `TradeSkillUIDocumentation.lua`, and original Professions and Auction House consumers.
