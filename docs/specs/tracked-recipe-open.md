# Open a tracked recipe

VERIFIED: Retail `TradeSkillUIDocumentation.lua:1073,1242` declares `C_TradeSkillUI.OpenRecipe` and the three-field `OPEN_RECIPE_RESPONSE`. The Objective Tracker recipe header calls `OpenRecipe`; the original Professions frame handles the response.

## What it must do

- [ ] Clicking an original tracked header for a recipe in a learned profession opens the original Professions panel on that exact recipe.
- [ ] Reopening a recipe does not remove it from the tracker.
- [ ] INFERRED: Unknown recipes or unknown professions do not start a session. The session opens the profession of the recipe.
- [ ] VERIFIED on Retail and Forever (clean-room answer 159, A.3): the response has the recipe, the skill line of its root category and the line of the expansion from the category tree: (2660, 164, 2477) on Retail, (2660, 164, 2938) on Forever. Without one of the two lines there is no event. The panel selects the line and the recipe.
- [ ] VERIFIED on Retail (clean-room answer 230, Q1), for a window open on another profession: the call sends `TRADE_SKILL_SHOW`, then `OPEN_RECIPE_RESPONSE`. In both handlers `C_TradeSkillUI.IsDataSourceChanging()` is true, the base profession is the new one and the child line is the old one. `TRADE_SKILL_DATA_SOURCE_CHANGING` follows. On a later tick the child line changes, then `TRADE_SKILL_DATA_SOURCE_CHANGED` and `TRADE_SKILL_LIST_UPDATE` follow, and `IsDataSourceChanging()` is false.
- [ ] VERIFIED on Retail (answer 230): a recipe of the open profession sends only `OPEN_RECIPE_RESPONSE`.
- [ ] INFERRED: a closed window, PTR and Forever have the same order. The next frame and the later tick are two OnUpdate passes. `CloseTradeSkill` and `OpenTradeSkill` drop a change that is not complete.
- [ ] INFERRED (from the original Lua, `Blizzard_ProfessionsFrame.lua`): the window keeps the response until the list update, then shows the recipe tab. Its tab change restores saved recipe-tab filters, so the window can show the line of those filters instead of the line of the recipe.

## Implementation inventory

- `src/c_api/c_trade_skill_profession_info.rs` resolves the lines, starts the data source change, publishes the response and completes the change on later ticks (`src/lua_api/on_update.rs`).

## Tests asserting this spec

- `tests/professions_api.rs`: the values of the response, the order of the events and the data source in each handler.
- `tests/blizzard_professions_loads.rs`: what the original window shows from the specialization tab and from the recipe tab.
- `tests/retail_visible_ui_18.rs`: original tracked headers reopen two distinct schematics.

## Out of scope

- UNKNOWN: native behaviour for a closed window, for a linked or guild view, and for an unlearned recipe outside a learned profession.
