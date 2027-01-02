# Adventure journal suggestions

`Blizzard_EncounterJournal/Mainline/Blizzard_EncounterJournal.lua:3045–3475` shows three suggestions: the card `Suggestion1` is the large one and asks for index 3; `Suggestion2` asks for 2 and `Suggestion3` for 1.

The rules are clean room answer 659 (Retail 12.1.5, WoW Forever 1.60.1; PTR was not checked), unless a line has a mark.

## What it must do

- [ ] Retail and PTR have the 702 rows of `AdventureJournal`. WoW Forever has no such table, so its list is empty.
- [ ] The shipped character has three suggestions: 642 (Trading Post), 854 (Random Dungeon) and 852 (Training Grounds). The conditions of the other rows depend on quests, items and events of a character, so `A_Admin.SetAdventureJournalSuggestions(id, ...)` gives the list of the server. UNKNOWN: how the server selects them.
- [ ] The highest priority comes first, and of equal ones the lowest ID. INFERRED: the server sends `PriorityMax`.
- [ ] `GetSuggestions(table)` clears the table, fills it and returns it; without a table it returns a new one. The places 1 and 2 are the first two suggestions. Place 3 is the suggestion 3 + offset. There is no wrap; an empty place has no key.
- [ ] `GetNumAvailableSuggestions()` is the length of the list minus 2, at least 0.
- [ ] `SetPrimaryOffset(offset)` takes 0 to the available count minus 1 and raises `invalid offset(%i)` for all others. A new offset sends `AJ_REFRESH_DISPLAY(false)`; the same offset sends nothing.
- [ ] A new list sends nothing for the same IDs, `true` for an empty list, else the notice; if the offset was not 0 and the large card still has suggestions, `false` comes first. The offset becomes 0. The notice is true for a new row of Type 6 at the maximum level, or a new row of Type 0 after `UpdateSuggestions(true)` (INFERRED: the meaning of the two tests).
- [ ] `UpdateSuggestions` sends no event.
- [ ] `buttonText` is absent for the action 0. A row of Type 0 whose quest is done or in the log (INFERRED) has the continue text and the button `AJ_ZONE_CONTINUE_BUTTON_TEXT`.
- [ ] With a dungeon a suggestion has `difficultyID`, `hideDifficulty` (flag 4), `isRandomDungeon`, `expansionLevel` and `ej_instanceID`. UNKNOWN: two fields of the dungeon also hide the difficulty.
- [ ] `GetReward(index)` with a dungeon gives its journal loot: `isRewardTable`, the most frequent item level (the lowest of equal ones) or the range (flag 2), one item, the reward text. Without loot it returns no value. INFERRED: the loot has no armor of another class, the item is the first one, and a random queue has the loot of its open dungeon with the lowest ID.
- [ ] `GetReward(index)` without a dungeon gives the first reward item whose condition passes, the currency and the reward text; a row of Type 0 with a currency or item rows has `AJ_ZONE_REWARD_DEFAULT_TEXT` instead of an empty text. Without all of them it returns no value. `A_Admin.SetAdventureJournalMetConditions(id, ...)` gives the conditions that the player meets; an item without a condition always passes. INFERRED: which column is the quantity and which one the order.
- [ ] `ActivateEntry(index)` sends the event of `ButtonActionType`: 1 `AJ_DUNGEON_ACTION`, 2 `AJ_RAID_ACTION`, 3 `AJ_QUEST_LOG_OPEN`, 4 `AJ_PVP_ACTION` (`AJ_PVP_SPECIAL_BG_ACTION` for the battleground list 1033), 5 `AJ_PVP_SKIRMISH_ACTION`, 6 `AJ_PVE_LFG_ACTION`, 7 `AJ_PVP_LFG_ACTION`, 8 `AJ_PVP_RBG_ACTION`, 9 `AJ_OPEN_COLLECTIONS_ACTION`, 10 `AJ_PVP_TRAINING_GROUNDS_ACTION`. Action 3 for a quest that the player does not have sends nothing: the client asks the server, and the result is UNKNOWN.
- [ ] An index outside 1 to 3 raises `Invalid adventure journal index.`.
- [ ] Not modeled: flag 8 (done after a click), because no row has it; `AJ_REWARD_DATA_RECEIVED`, because item data is always loaded.
- [ ] Mists, Era and Anniversary have the namespace with an empty list: their stock `UIParent.lua` asks `CanBeShown` without a nil test.
- [ ] A wrong argument raises the usage text (clean room 421, 425).

## Implementation inventory

- `src/c_api/c_adventure_journal.rs`, `crates/sim-quests/src/c_api/c_adventure_journal/reward.rs`, `data/blizzard/adventure_journal.tsv`, `data/blizzard/adventure_journal_items.tsv`, `tools/gen_adventure_journal.py`

## Tests asserting this spec

- `tests/adventure_journal.rs`
