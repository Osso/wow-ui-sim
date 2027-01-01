# Quest details

Presentation values of a quest that the server sends with the quest record.

## What it must do

- [ ] `A_Admin.SetQuestDetails` supplies one record by quest ID. Without a record a quest suggests no group, has no completion or waypoint text and no theme, is not sequenced and is not a threat quest.
- [ ] `C_QuestLog.GetSuggestedGroupSize(questID)` and `suggestedGroup` of `C_QuestLog.GetInfo` read the record. `GetSuggestedGroupSize()` reads the quest of the NPC window. Wrath: `GetQuestLogGroupNum`, `GetSuggestedGroupNum` and `GetQuestLogTitle`.
- [ ] `GetQuestLogCompletionText(questLogIndex)` gives the text that the objective tracker shows for a complete quest. `C_QuestLog.GetNextWaypointText(questID)` gives the travel step; without a completion text it replaces "Ready for turn-in".
- [ ] `IsQuestSequenced(questID)` and `C_QuestLog.IsThreatQuest(questID)` read the record.
- [ ] `C_QuestLog.GetQuestDetailsTheme(questID)` returns the `QuestTheme` structure of the stock API documentation, without `mapPinInfo`.
- [ ] `C_QuestLog.GetTimeAllowed(questID)` returns the limit and the elapsed seconds of a timer from `A_Admin.SetQuestTimer`, and nothing when no timer runs. The objective tracker shows a timer bar.
- [ ] `A_Admin.SetQuestRewardHonor` and `SetQuestRewardSkillPoints` supply the honor and the profession points of the reward panel.

## Test coverage

- `tests/quest_details.rs` — stock objective tracker, quest window and `QuestUtil`.
- `tests/wrath_quest_abandon.rs::original_selection_renders_supplied_suggested_group_size` — Wrath quest log.

## Known gaps

- [ ] `mapPinInfo` of the theme has no input.
- [ ] The elapsed time at the limit gives nothing (INFERRED).
