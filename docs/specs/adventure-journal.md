# Adventure journal suggestions

`Blizzard_EncounterJournal/Mainline/Blizzard_EncounterJournal.lua:3045–3475` shows three suggestions: the card `Suggestion1` is the large one and asks for index 3, the cards at the right side ask for 2 and 1.

Question 659 to the clean room is open; the rules marked INFERRED come from the stock consumers and the rows.

## What it must do

- [ ] Retail and PTR have the 702 rows of `AdventureJournal`. WoW Forever has no such table, so its list is empty.
- [ ] The shipped character has three suggestions: 642 (Trading Post), 854 (Random Dungeon) and 852 (Training Grounds). The conditions of the other rows depend on quests, items and events of a character, so `A_Admin.SetAdventureJournalSuggestions(id, ...)` gives them. INFERRED: a high priority comes first.
- [ ] `GetSuggestions(table)` fills the places 1 to 3. INFERRED: place 3 has the suggestion of the primary offset, 2 and 1 the next ones, and the list starts again behind its end.
- [ ] `SetPrimaryOffset(offset)` keeps the offset in the list and sends `AJ_REFRESH_DISPLAY(false)`: the stock arrows do not draw the page themselves.
- [ ] `GetReward(index)` takes a place. It gives the reward text and the currency of the row, nil without both. UNKNOWN: the item of a dungeon reward.
- [ ] `ActivateEntry(index)` takes a place and sends the event of the row's `ButtonActionType`: 1 `AJ_DUNGEON_ACTION`, 2 `AJ_RAID_ACTION`, 3 `AJ_QUEST_LOG_OPEN`, 4 `AJ_PVP_ACTION`, 5 `AJ_PVP_SKIRMISH_ACTION`, 6 `AJ_PVE_LFG_ACTION`, 8 `AJ_PVP_RBG_ACTION`, 10 `AJ_PVP_TRAINING_GROUNDS_ACTION` (INFERRED).
- [ ] Mists, Era and Anniversary have the namespace with an empty list: their stock `UIParent.lua` asks `CanBeShown` without a nil test.
- [ ] A wrong argument raises the usage text (clean room 421, 425).

## Implementation inventory

- `src/c_api/c_adventure_journal.rs`, `data/adventure_journal.tsv`, `tools/gen_adventure_journal.py`

## Tests asserting this spec

- `tests/adventure_journal.rs`
