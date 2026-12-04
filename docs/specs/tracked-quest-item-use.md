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
