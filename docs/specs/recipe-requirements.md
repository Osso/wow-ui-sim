# Recipe requirements, products by quality, and recipe source

What the profession windows say about a recipe and about the owner of the recipes.

## What it must do

- [ ] `C_TradeSkillUI.GetRecipeRequirements(recipeID)` gives the spell focus, then the tools, as `{name, type, met}`. VERIFIED: names from `SpellCastingRequirements`, `SpellFocusObject` and [the tools of spells](tooltip-spell-requirements.md); field names from the stock schematic form. INFERRED: the order.
- [ ] A tool is met when the character carries one that fits. The world has no objects, so a spell focus is near until `A_Admin.SetSpellFocusNearby(name, false)`. `GetTradeSkillTools` and `GetCraftSpellFocus` read the same state.
- [ ] The Retail character carries a Blacksmith Hammer.
- [ ] `GetRecipeQualityItemIDs(recipeSpellID)` gives the products from the lowest quality to the highest, and nil for a recipe without quality tiers. VERIFIED data: `CraftingDataItemQuality`.
- [ ] `GetFactionSpecificOutputItem` gives nil: no recipe of the table has another product for the other faction.
- [ ] `A_Admin.OpenTradeSkillFrom(skillLineID, source, ownerName)` opens the window with the recipes of `player`, `guild`, `guildMember`, `linked` or `runeforging`. `IsTradeSkillGuild`, `IsTradeSkillGuildMember`, `IsTradeSkillLinked` (also the name of the owner) and `IsRuneforging` tell the source. Closing the window or a usual open gives the player again.
- [ ] `GetTradeSkillCooldown` and `GetCraftCooldown` give the seconds of the same cooldown as [`GetRecipeCooldown`](recipe-cooldown.md), or nil.

## Implementation inventory

- `crates/sim-items/src/lua_api/globals/missing_surface/professions_recipe_needs.rs`, `professions.rs`
- `crates/sim-items/src/c_api/c_trade_skill_cooldown.rs`
- `data/blizzard/professions/`, `tools/gen_mainline_recipes.py`

## Tests asserting this spec

- `tests/recipe_requirements.rs`
