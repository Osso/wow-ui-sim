# Wrath quest log panel

Wrath is client 3.3.5a (build 12340, interface 30300). The legacy quest globals read `QuestLogState`, the same model as `C_QuestLog`. Consumers: `FrameXML/QuestLogFrame.lua`, `QuestInfo.lua`, `WatchFrame.lua`, `QuestFrame.lua`.

## What it must do

- [ ] Zones are header rows in name order; quests keep log order. A quest without a zone has no header. INFERRED.
- [ ] `GetNumQuestLogEntries` gives visible rows and quests. A collapsed header hides its quests; they move behind the visible rows, so a watched quest keeps an index. INFERRED from `WatchFrame.lua`, which reads watched quests by log index.
- [ ] `SelectQuestLogEntry` on a header keeps the selection; on an unknown row it clears it.
- [ ] `CollapseQuestHeader` and `ExpandQuestHeader` take a header or quest row, 0 for all, and send `QUEST_LOG_UPDATE`.
- [ ] `GetQuestLink` and `IsUnitOnQuest` take a log row. The player is on each active quest; a party member only on supplied ones.
- [ ] Reward choices, reward money and item links come from the selected quest (log) or the open dialog (giver).
- [ ] `A_Admin.SetQuestTimer(questID, seconds)` supplies a countdown. `GetQuestTimers` gives the seconds that remain in log order; `GetQuestLogTimeLeft` is nil without a timer. INFERRED: no value goes below zero.
- [ ] `GetQuestLogPushable` is 1 for a shareable quest. `QuestLogPushQuest` records the request only in a group.
- [ ] `GetQuestWorldMapAreaID(questID)` gives area and floor, 0 and 0 without a map. Seeded area IDs are INFERRED.
- [ ] `DeclineQuest` drops the offer, leaves the NPC and sends `QUEST_FINISHED`.
- [ ] `ShiftQuestWatches(from, to)` moves one manual watch.

## Seeded scenario

| Quest | Zone | Attributes |
| --- | --- | --- |
| 80000 The Lost Expedition | Dun Morogh | Group (3), shareable, two reward choices |
| 80001 Defending the Gates | Elwynn Forest | complete, shareable, 15 silver |
| 90001 Glittering Geodes | The Storm Peaks | |
| 90101 Earthen Relic Recovery | The Storm Peaks | daily |

No quest has a timer by default.

## Known gaps

- A timed quest selected in the quest log raises an error in `QuestInfo_ShowTimer`: `GetTop()` gives no value because an unanchored XML `FontString` keeps its default anchor to the unanchored `QuestInfoFrame`. Native behaviour is under question.
- `GetQuestLogCompletionText` returns nothing, so the tracker shows an empty line under a complete quest.
- `QuestLogPushQuest` sends no system message.
- Reward spells have no spell ID, so they have no spell link.

## Tests asserting this spec

`tests/wrath_quest_log_panel.rs`. Not run yet: the source was written without a build.
