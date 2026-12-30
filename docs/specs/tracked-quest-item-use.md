# Tracked quest item use

VERIFIED: `Blizzard_ObjectiveTrackerShared.xml:4–23` selects the original quest item button; `Blizzard_ObjectiveTrackerShared.lua:94–115` calls `UseQuestLogSpecialItem` with the displayed log index. The pinned generated API documentation does not declare the legacy function.

## What it must do

- [ ] Clicking the original quest-item button submits the current quest ID and its associated item ID.
- [ ] Headers and absent special items do not submit a request. Submission does not independently remove an item or complete the quest.

- [ ] Mists, Era and Anniversary have `UseQuestLogSpecialItem`, `IsQuestLogSpecialItemInRange` and `GetQuestLogSpecialItemCooldown` (VERIFIED names: both classic captures). The click in the Mists tracker (`Blizzard_UIPanels_Game/Wrath/WatchFrame.lua:1342`) uses the first copy that the player carries, as `C_Item.UseItemByName` does (INFERRED). `GetQuestLogSpecialItemInfo` gives link and picture of that copy, and 0 charges when no charges are supplied (INFERRED).

## Implementation inventory

- `src/c_api/quest_special_item.rs` holds outgoing requests separately from cache lookups.
- `src/lua_api/globals/quest_surface/task_quest.rs` resolves the live log index and its association.

## Tests asserting this spec

- `tests/classic_quest_buttons.rs`: the Mists tracker button uses the carried item.
- `tests/retail_visible_ui_18.rs`: original tracker item buttons submit two different tracked quests and items.

## Out of scope

- UNKNOWN: native cast, range, charges, cooldown and server outcome.

### Quest item range indication (INFERRED)

- [x] Retail `IsQuestLogSpecialItemInRange(logIndex)` projects the supplied range state as 0 (outside range), 1 (inside range), or nil (no observation). `GetQuestLogSpecialItemInfo(logIndex)` projects supplied charges so the original on-update logic can detect changes. See `Blizzard_ObjectiveTracker/Blizzard_ObjectiveTrackerShared.lua:46–73`; no generated declaration was found for the legacy range global.
- Test: `tests/challenge_mode_run.rs::original_quest_item_range_indicator_uses_supplied_state`, which exercises the selected template's indicator colors.

### Retail owned item presentation (INFERRED, R88h262)

- For a tracked special item represented in ordinary carried bags, project the modeled owned hyperlink (or the existing catalog link formatter) and catalog file texture through the first and second returns of `GetQuestLogSpecialItemInfo`. Preserve supplied charges and the existing completion flag. The simulator selects the first matching carried slot in ascending order; native copy selection, exact link, non-inventory items and absent-item arity remain UNKNOWN.
- VERIFIED consumer roles: `Blizzard_ObjectiveTrackerShared.lua:94–114` inserts the first result and applies the second as the item texture.
- `tests/ui_fix_77.rs`: independent icon and Shift-click regressions for two supplied items, with original backpack and hover controls.
- **VERIFIED (test source):** The tracker hover cases in `tests/forever_visible_ui_16.rs` use `A_Admin.SetQuestLogSpecialItem` and a single eligible carried copy. On Retail they check that the first two `GetQuestLogSpecialItemInfo` results match the bag hyperlink and catalog icon. On Forever they check the legacy `nil, itemID` results. The tooltip data must identify the same owned instance as the bag tooltip on both profiles.
