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
- [ ] The next items are VERIFIED on Retail 12.1.5.70688 (clean-room answer 231) and INFERRED on PTR and Forever.
- [ ] From a closed or never-opened window, the handlers of `TRADE_SKILL_SHOW` and `OPEN_RECIPE_RESPONSE` see the new base profession and a child table with `professionID` 0, `sourceCounter` 0, empty `professionName` and `expansionName`, and no `profession` or parent fields (the absent fields: INFERRED).
- [ ] `C_TradeSkillUI.SetProfessionChildSkillLineID` selects and saves a line of the current profession in the call and sends no event. During a change the current profession is the new one, and the line stays after the change. Any other id changes nothing and is no error.
- [ ] At the change, the child line is the saved line if the character can open with it, else the newest one. Only `SetProfessionChildSkillLineID` saves a line. The recipe is not an input.
- [ ] `ProfessionInfo.sourceCounter` is one client-wide count from 0. It goes up once for each data source change, before the handlers of `TRADE_SKILL_DATA_SOURCE_CHANGED`. A close keeps it. A table of a failed lookup has 0. INFERRED: `OpenTradeSkill` of another profession counts one change in its call.
- [ ] INFERRED (this model and the original Lua): the window keeps the response until the list update, selects the line of the recipe (`Blizzard_ProfessionsFrame.lua:104`), then shows the recipe tab (`:133`). If the tab changes, it restores the recipe-tab filters (`:440`, `Blizzard_Professions.lua:1195`) or, with none saved, the default filters (`Blizzard_Professions.lua:1155`). Each selects a line again (`:199`). So from the specialization tab, and from a window never opened, the window can show another line than the line of the recipe. Forever has no tabs.

## Implementation inventory

- `src/c_api/c_trade_skill_profession_info.rs` resolves the lines, starts the data source change, publishes the response and completes the change on later ticks (`src/lua_api/on_update.rs`).
- `src/lua_api/globals/missing_surface/professions.rs` and `professions/professions_tables.rs`: the line selection, the saved line and the `ProfessionInfo` tables.

## Tests asserting this spec

- `tests/professions_api.rs`: the values of the response, the order of the events and the data source in each handler.
- `tests/blizzard_professions_loads.rs`: what the original window shows from the specialization tab and from the recipe tab.
- `tests/retail_visible_ui_18.rs`: original tracked headers reopen two distinct schematics.

## Out of scope

- UNKNOWN: native behaviour for a linked or guild view, and for an unlearned recipe outside a learned profession.

## Known gaps (current cycle)

- [ ] INFERRED (from answer 231, not changed): outside an `OpenRecipe` change, a closed window has no child line in the client. `GetChildProfessionInfo` of the simulator gives the last line after a close and the first learned profession before any open.
- [ ] UNKNOWN: the child line when the character can open with no line. The simulator keeps the profession itself (answer 159).
