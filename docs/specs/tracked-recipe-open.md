# Open a tracked recipe

VERIFIED: Retail `TradeSkillUIDocumentation.lua:1073,1242` declares `C_TradeSkillUI.OpenRecipe` and the three-field `OPEN_RECIPE_RESPONSE`. The Objective Tracker recipe header calls `OpenRecipe`; the original Professions frame handles the response.

## What it must do

- [ ] Clicking an original tracked header for a recipe in a learned profession opens the original Professions panel on that exact recipe.
- [ ] Reopening a recipe does not remove it from the tracker.
- [ ] INFERRED: Unknown recipes or unknown professions do not start a session. The simulator catalog currently resolves tracked Blacksmithing recipes to the base skill line.

## Implementation inventory

- `src/c_api/c_trade_skill_profession_info.rs` resolves the skill line, opens the session, and publishes the documented response.

## Tests asserting this spec

- `tests/retail_visible_ui_18.rs`: original tracked headers reopen two distinct schematics.

## Out of scope

- UNKNOWN: native deferred load and learned-versus-unlearned recipe behavior outside a learned profession.
