# Classic quest rewards

Reward getters and the NPC quest window of the stock quest frames of Mists, Era and Anniversary, over the quest reward state that Retail uses, and the reward spell of Wrath.

## What it must do

### Supplied state

- [ ] `A_Admin.SetQuestLogRewardItems(questID, items [, currencies [, spell]])` supplies the fixed rewards of a quest on every client. A currency row is `{currencyID, name, texture, amount}`. It refuses an unknown currency and an amount below 1, and changes nothing. Without `currencies` the currency rows stay.
- [ ] `GetNumQuestLogRewards` and `GetQuestLogRewardInfo(index [, questID])` read the supplied item rows of the quest, or of the selected quest; the sixth return is the item ID.
- [ ] `A_Admin.SetQuestRewardChoices(questID, items)` supplies the choices on every client.
- [ ] `A_Admin.SetQuestRewardMoney`, `SetQuestRewardXP`, `SetQuestRewardTitle` and `SetQuestRewardText` supply money, XP, title and completion text by quest ID on every client, also for a quest that is only offered. See [quest admin API](../admin-api/quests.md). Without input the money and XP are 0, the title is nil and the text is empty.
- [ ] The third argument of `A_Admin.OpenQuestNpc` and `OpenMultiQuestNpc` supplies the greeting that `GetGreetingText` returns.
- [ ] `A_Admin.SetQuestProgressRequirements` supplies the progress dialog rows on every client; a row takes an optional `itemID`.

### One row model

- [ ] A quest has one list of fixed rewards and one list of choices. Counts, getters, links and tooltips read them, in the quest window and in the quest log.
- [ ] `GetQuestItemInfo(type, index)` returns name, texture, count, quality, isUsable and item ID of the actual row for `reward`, `choice` and `required`; the item ID is nil when the input names none. Wrath returns no item ID (3.3.5a).
- [ ] A `required` row takes its quality from the item data and has no isUsable (INFERRED).
- [ ] A quest without supplied rows has none: counts are 0 and the getters and links return nothing.

### NPC quest window (Mists, Era, Anniversary)

- [ ] The greeting panel of a quest giver without gossip opens without a Lua error. `IsActiveQuestLegendary(index)` answers from the legendary flag of that active quest.
- [ ] The close button of the quest window calls `CloseQuest` ([contract](quest-giver-close.md)).
- [ ] The greeting title button of an active quest opens the progress panel, or the reward panel for a ready quest.
- [ ] The progress panel shows the required rows. Its complete button opens the reward panel for a ready quest.
- [ ] `A_Admin.SetQuestRequiredMoney(questID, copper)` supplies the required money of a quest on every client. `GetQuestMoneyToGet` returns it on the progress panel and on the reward panel, whose complete button asks `CONFIRM_COMPLETE_EXPENSIVE_QUEST` first (TBC and later).
- [ ] `GetQuestLogRequiredMoney([logRow])` and `C_QuestLog.GetRequiredMoney([questID])` return the same value. Without an argument they read the selected quest. The stock quest log shows it.
- [ ] The complete button of the reward panel claims the quest with the clicked choice. Without a choice, when the quest has two or more, it does nothing else than report the error.

### Quest window and log buttons (Mists, Era, Anniversary)

- [ ] Accept adds the offered quest to the log. On Mists, a quest with record flag 8192 first asks `CONFIRM_ACCEPT_PVP_QUEST` (INFERRED from the Retail predicate). Era and Anniversary stock code does not ask.
- [ ] Decline drops the offer. Mists closes the window at once; Era and Anniversary call `DeclineQuest` and wait for the answer ([contract](quest-giver-close.md)).
- [ ] `SetAbandonQuest` only marks the selected quest: a click on a quest in the log removes nothing. `GetAbandonQuestName` names the marked quest; a later selection does not change the mark (VERIFIED on Mists 5.5.4.70631, clean-room request 240; INFERRED on Era and Anniversary). `AbandonQuest`, which the popup calls, removes it and sends `QUEST_REMOVED(questID)` and `QUEST_LOG_UPDATE` (event list and order INFERRED). The popup names the [quest items](wrath-quest-abandon.md) that are destroyed.

### Quest log rows (Mists, Era, Anniversary)

- [ ] The rows are those that `GetNumQuestLogEntries` counts: the zone header, then one row for each quest in the log. The first return is the number of rows, the second the number of quests.
- [ ] A row gives the title, level, quest ID and completion of its quest. Its description and objectives are those of the quest.
- [ ] A quest that `A_Admin.SetQuestLogEntry` supplies has a row, and `A_Admin.SetQuestObjectives` supplies its objectives. An abandoned or turned-in quest has none.
- [ ] `GetQuestLogTitle` gives 17 values for each number. The quest ID is 0 for a header and for an index without a row, thus the stock detail window opens with no selected quest. An argument that is no number gives the usage error, also for `GetQuestTagInfo` (VERIFIED on Mists, clean-room answer 551; INFERRED on Era and Anniversary, and that the title is nil without a row).
- [ ] The selection belongs to the quest: `GetQuestLogSelection` returns its current row.
- [ ] `SelectQuestLogEntry` on the zone header keeps the selection; on an unknown row it clears it. The stock header click can thus collapse the header and, on the second click, expand it. INFERRED.
- [ ] `CollapseQuestHeader(row)` and `ExpandQuestHeader(row)` take the row of the zone header, or 0 for all headers, and send `QUEST_LOG_UPDATE`. A collapsed header keeps its own row. `GetNumQuestLogEntries` then counts no quest rows, the quest count stays, and the header reports `isCollapsed`.
- [ ] A quest under a collapsed header stays watched. It keeps an index after the row count, which the stock tracker reads (`Wrath/WatchFrame.lua:179`). `GetQuestSortIndex(row)` returns the header row of a quest.
- [ ] `GetQuestTagInfo(questID)` gives the tag ID and its name, nothing for a quest without a tag or an unknown quest (VERIFIED on Mists, clean-room answers 377 and 551; INFERRED: the English names). No world quest values. `C_QuestLog.GetQuestInfo(questID)` gives the title. `GetQuestPOILeaderBoard(index, row)` is the objective of that row (INFERRED: same order). The globals `GetSuperTrackedQuestID` and `SetSuperTrackedQuestID` are those of `C_SuperTrack`.
- [ ] The zone header reports `isOnMap` while the log has a quest, as the quest rows do. The stock Mists map collapses each other header at world entry (`Wrath/QuestMapFrame.lua:366`). INFERRED.
- [ ] `displayQuestID` of `GetQuestLogTitle` is a boolean: the CVar `displayQuestID` that the stock map reads (`Wrath/QuestMapFrame.lua:907`). It is false when the CVar has no value. INFERRED.
- [ ] `AddQuestWatch(row)` and `RemoveQuestWatch(row)`, and `C_QuestLog` with a quest ID, change the watch list and send `QUEST_WATCH_LIST_CHANGED(questID, added)`. Only a quest of the log can be watched. Abandon and turn-in remove the watch. Watches keep the order in which they were added.
- [ ] At the start the character watches the quests of its log (simulator policy). A quest that enters the log later is not watched until an addition. The stock Mists log adds it on `QUEST_ACCEPTED` when `autoQuestWatch` is set.

### Accept and turn-in (Mists, Era, Anniversary)

- [ ] `AcceptQuest` sends `QUEST_ACCEPTED(logRow, questID)`; the row is the row of the quest in the log.
- [ ] Accept and turn-in then send `UNIT_QUEST_LOG_CHANGED("player")` and `QUEST_LOG_UPDATE`, so that the stock tracker draws the current log (INFERRED order).

### Currency rewards

| Getter | Clients | Returns |
|---|---|---|
| `GetNumQuestLogRewardCurrencies([questID])` | Mists, Era, Anniversary | count |
| `GetQuestLogRewardCurrencyInfo(index [, questID])` | Mists, Era, Anniversary | name, texture, amount, currencyID, quality |
| `GetNumRewardCurrencies()` | Mists, Era, Anniversary | count of the dialog quest |
| `GetQuestCurrencyInfo(type, index)` | Mists, Era, Anniversary | name, texture, amount, quality |
| `GetQuestCurrencyID(type, index)` | Mists, Era, Anniversary | currencyID |
| `GetMaxRewardCurrencies()` | Mists, Era, Anniversary | 4 (INFERRED) |

- [ ] A missing row returns nothing. The `required` type has no rows.
- [ ] Wrath stock frames call no currency getter, so Wrath has none.

### Values that the stock reward panel reads

- [ ] `GetRewardArenaPoints`, `GetQuestLogRewardArenaPoints`, `GetRewardTalentPoints` and `GetQuestLogRewardTalents` give the values of the selected quest, 0 by default.
- [ ] Mists, Era and Anniversary do not have `ProcessQuestLogRewardFactions`. VERIFIED: the Mists 5.5.4.70631 and Era 1.15.9.70576 client images do not contain the name; INFERRED for Anniversary. `Vanilla/QuestInfo.lua:476` and `TBC/QuestInfo.lua:476` call it only for a template with `questLog`. The loaded files display only `QUEST_TEMPLATE_REWARD` and `QUEST_TEMPLATE_DETAIL` (`Classic/QuestFrame.lua:133`, `:761`), which have none. The quest log window fills its own buttons (`QuestFrameItems_Update`).

### Reward spell (Wrath)

- [ ] `GetRewardSpell` and `GetQuestLogRewardSpell` give the spell that the fourth argument supplies.
- [ ] `SetQuestRewardSpell()` and `SetQuestLogRewardSpell()` show the reward spell of the dialog quest and of the selected quest, with `OnTooltipSetSpell`. A quest without a reward spell keeps the old content. Only the Wrath frames call them.

## Tests asserting this spec

- `tests/classic_quest_log_rows.rs` (Mists, Era, Anniversary)
- `tests/classic_quest_rewards.rs` (Mists, Era, Anniversary)
- `tests/quest_abandon_items_legacy.rs` (Wrath, Mists, Era, Anniversary)
- `tests/classic_quest_buttons.rs` (Mists, Era, Anniversary)
- `tests/classic_gossip_window.rs` `a_quest_giver_without_gossip_opens_the_quest_window` (Mists, Era, Anniversary)
- `tests/wrath_world_trade/quest_tooltips.rs` (Wrath)

## Known gaps (current cycle)

- [ ] No input supplies honor or skill point rewards: the getters give 0 or nil.
- [ ] The auto-accept path of the Accept button is not reachable: no input makes a quest auto-accept. `PlayAutoAcceptQuestSound` is absent.
- [ ] Turn-in does not take the required money from the player.
- [ ] Era and Anniversary stock frames make no currency reward button (`Vanilla/QuestInfo.lua:786` is commented out).
