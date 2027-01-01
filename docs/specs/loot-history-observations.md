# Retail loot history observations

Retail Loot Rolls reads encounter and drop observations supplied by the simulator host. The history does not settle rolls. See [the model and data flow](../wiki/systems/retail-loot-history.md).

## What it must do

- [ ] **INFERRED (R88h210):** A local `RollOnLoot` choice and roll-dialog closure alone do not add history. Retail `A_Admin.EndLootRoll(rollID, historyReplyJson)` can supply an encounter and one associated drop. The JSON has `encounterID`, `encounterName`, `startTime`, `duration`, and `drop` with `lootListID`, `itemHyperlink`, and `playerRollState`. Supply time in simulator clock seconds and a state from `Enum.EncounterLootDropRollState`. The two IDs are history keys, not derived from the dialog roll ID.
- [ ] **INFERRED (R88h210):** An accepted reply publishes `LOOT_HISTORY_UPDATE_ENCOUNTER` and `LOOT_HISTORY_UPDATE_DROP` after storing the observation. Reads preserve separate encounters and drops after dialogs close. Pass drops follow other drops, so the panel can group them under its original Passed heading. Without a reply, retain the existing empty state.
- [ ] **INFERRED (R88h210):** A choice-only reply does not supply a winner, leader, roll value, or all-passed settlement. Native messages, retention, and event timing are UNKNOWN.

## Selection and tests

**VERIFIED:** `Blizzard_UIPanels_Game_Mainline.toc:43–44` selects the original `Mainline/GroupLootFrame.lua/xml` and routes its buttons to `RollOnLoot`. `Blizzard_FrameXML.toc:119–120` selects `Mainline/LootHistory.lua/xml`; Lua lines 314–331 and 496–524 read the encounter list and project drop rows. `LootHistoryDocumentation.lua:11–72,106–125,131–195` declares the getters, update payloads, enums, and record fields.

- `crates/sim-items/src/c_api/c_loot_history.rs` and `crates/sim-items/src/c_api/c_loot_history/model.rs`: host observations and Lua projections.
- `tests/retail_visible_ui_42.rs::original_loot_history_retains_dungeon_greed_and_raid_pass`: original Greed and Pass controls, explicit replies, two distinct original history rows, and pending results.
