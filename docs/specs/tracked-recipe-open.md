# Open a tracked recipe

VERIFIED: Retail `TradeSkillUIDocumentation.lua:1073,1242` declares `C_TradeSkillUI.OpenRecipe` and the three-field `OPEN_RECIPE_RESPONSE`. The Objective Tracker recipe header calls `OpenRecipe`; the original Professions frame handles the response.

## What it must do

- [ ] Clicking an original tracked header for a recipe in a learned profession opens the original Professions panel on that exact recipe.
- [ ] Reopening a recipe does not remove it from the tracker.
- [ ] INFERRED: Unknown recipes or unknown professions do not start a session. The session opens the profession of the recipe.
- [ ] VERIFIED on Retail and Forever (clean-room answer 159, A.3): the response has the recipe, the skill line of its root category and the line of the expansion from the category tree: (2660, 164, 2477) on Retail, (2660, 164, 2938) on Forever. Without one of the two lines there is no event. The panel selects the line and the recipe.
- [ ] INFERRED: `TRADE_SKILL_LIST_UPDATE` follows the response. The original window keeps a response for another line until this event (`Blizzard_ProfessionsFrame.lua`).
- [ ] Native order for another own profession while the window is open (clean-room item 230, Retail 70688; open in the program): in the call `TRADE_SKILL_SHOW`, then `OPEN_RECIPE_RESPONSE` (VERIFIED on the open path), with `IsDataSourceChanging()` true, the base profession new and the child profession old (VERIFIED); `TRADE_SKILL_DATA_SOURCE_CHANGING` at the next queue flush (INFERRED before the next two); on a later tick the child changes, then `TRADE_SKILL_DATA_SOURCE_CHANGED` and `TRADE_SKILL_LIST_UPDATE` (VERIFIED order). The original window holds the response until the change ends and shows the recipe tab. A recipe of the open profession sends only the response (VERIFIED). The program sends the response without the change state, so no test asserts that the recipe tab shows.

## Implementation inventory

- `src/c_api/c_trade_skill_profession_info.rs` resolves the skill line, opens the session, and publishes the documented response.

## Tests asserting this spec

- `tests/professions_api.rs`: the values of the response and the update after it.
- `tests/blizzard_professions_loads.rs`: the original window selects the line and the recipe.
- `tests/retail_visible_ui_18.rs`: original tracked headers reopen two distinct schematics.

## Out of scope

- UNKNOWN: native deferred load and learned-versus-unlearned recipe behavior outside a learned profession.
