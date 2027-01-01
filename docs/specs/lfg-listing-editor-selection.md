# Retail listing editor selection

Contract for the original Retail panel consumer.

## What it must do

- [x] The original Start a Group button opens a listing editor for Dungeons and Raids and assigns an activity from the chosen category.
- [ ] Activity and group filters use the declared Retail PvE/PvP bits (4/8).
- [x] INFERRED: `CreateScenarioListing` uses the active listing lifecycle and retains the scenario ID, activity, item level, auto-accept and privacy inputs in the listing (Retail `LFGListInfoDocumentation.lua:86–103`, original `Mainline/LFGList.lua:1245`). VERIFIED (R88h188): zero or unresolved scenario ID rejects. Other native validation is UNKNOWN.
- [ ] INFERRED: the expensive activity read reports a supplied current-area flag. An associated owned challenge map returns its activity, group and keystone level and selects that activity in Dungeons. An absent association returns nothing. A prebuilt title uses the activity name and supplied matching keystone level.

## Implementation inventory

- `src/c_api/c_lfg_list_creation.rs`, `crates/sim-social/src/lua_api/globals/lfg_list/catalog.rs`.

## Tests asserting this spec

- `tests/retail_visible_ui_12.rs`.

## Known gaps (current cycle)

- Native combined masks, activity-to-challenge-map associations, and title formatting remain unverified. Retail declarations: `LFGConstantsDocumentation.lua:51–65`, `LFGListInfoDocumentation.lua:121,318,350,589,862`; undeclared current-area query: original `Blizzard_GroupFinder/Mainline/LFGList.lua:3990`.
