# Tracked quest item use

VERIFIED: `Blizzard_ObjectiveTrackerShared.xml:4–23` selects the original quest item button; `Blizzard_ObjectiveTrackerShared.lua:94–115` calls `UseQuestLogSpecialItem` with the displayed log index. The pinned generated API documentation does not declare the legacy function.

## What it must do

- [ ] Clicking the original quest-item button submits the current quest ID and its associated item ID.
- [ ] Headers and absent special items do not submit a request. Submission does not independently remove an item or complete the quest.

## Implementation inventory

- `src/c_api/quest_special_item.rs` holds outgoing requests separately from cache lookups.
- `src/lua_api/globals/quest_surface/task_quest.rs` resolves the live log index and its association.

## Tests asserting this spec

- `tests/retail_visible_ui_18.rs`: original tracker item buttons submit two different tracked quests and items.

## Out of scope

- UNKNOWN: native cast, range, charges, cooldown and server outcome.

### Quest item range indication (INFERRED)

- [x] Retail `IsQuestLogSpecialItemInRange(logIndex)` projects the supplied range state as 0 (outside range), 1 (inside range), or nil (no observation). `GetQuestLogSpecialItemInfo(logIndex)` projects supplied charges so the original on-update logic can detect changes. See `Blizzard_ObjectiveTracker/Blizzard_ObjectiveTrackerShared.lua:46–73`; no generated declaration was found for the legacy range global.
- Test: `tests/challenge_mode_run.rs::original_quest_item_range_indicator_uses_supplied_state`, which exercises the selected template's indicator colors.
