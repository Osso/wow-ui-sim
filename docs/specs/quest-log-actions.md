# Quest log actions and rewards

Retail and Forever use a two-stage abandonment operation. `C_QuestLog.SetAbandonQuest` snapshots an eligible selected quest without removing it. `GetAbandonQuest` reads the marked ID (`0` means no mark, INFERRED from its non-nil numeric return and the existing quest-ID sentinel). `GetAbandonQuestItems` returns the marked quest's supplied item IDs, or nothing when there are none. `AbandonQuest` rechecks eligibility, removes the marked quest from active log and watch membership, clears its pending offer and mark, removes its explicitly designated quest-owned inventory items, then emits the inventory events, `QUEST_REMOVED(questID, wasReplayQuest)` and `QUEST_LOG_UPDATE`. `wasReplayQuest` is always false: the model has no replay quests (payload VERIFIED in `QuestLogDocumentation.lua`; order INFERRED). Changing the selection does not change the marked quest.

`A_Admin.SetQuestAbandonItems(questID, jsonIDs)` supplies the list of item IDs that are destroyed on abandonment. Only an active quest accepts these IDs. The model does not infer ownership from ordinary item type or rarity.

`GetHeaderIndexForQuest` projects membership onto the existing single-header log. Unknown or removed quests have no header. `A_Admin.SetQuestMajorFactionRewards(questID, jsonPairs)` supplies ordered positive `(factionID, amount)` pairs for an active quest. `GetQuestLogMajorFactionReputationRewards` reads those rows; `DoesQuestAwardReputationWithFaction` checks both these and ordinary reputation rewards. Abandoning a quest removes its active reward records.

These are INFERRED best-guess behaviors from [SetAbandonQuest](https://warcraft.wiki.gg/wiki/API_C_QuestLog.SetAbandonQuest), [GetAbandonQuestItems](https://warcraft.wiki.gg/wiki/API_C_QuestLog.GetAbandonQuestItems), the pinned `QuestLogDocumentation.lua`, and `QuestMapFrame.lua` / `GameDialogDefs.lua`. The existing native-evidenced `CanAbandonQuest` predicate remains unchanged.

`GetQuestLogQuestType([index])` gives exactly one number and no error, the quest info ID of a quest. Answer 377: **VERIFIED** on Mists, Retail, PTR and Forever, **INFERRED** on Era and Anniversary. Wrath does not have it, because no stock file calls it.

- [ ] A number or a numeric string is a quest log index; the fraction is dropped. A header, 0, a negative index and an index above the count give 0.
- [ ] No argument, nil and a value that is no number read the selected quest; 0 without a selection.
- [ ] A quest without a type gives 0.
- [ ] On Retail, PTR and Forever it is the value of `C_QuestLog.GetQuestType`, supplied by `A_Admin.SetQuestOfferClassification`. The Classic clients do not have that function; there it is the tag ID, the first result of `GetQuestTagInfo`. The stock Mists watch frame compares it with `QUEST_TYPE_SCENARIO` (`Wrath/WatchFrame.lua:955`).

Test: `tests/quest_log_quest_type.rs`.
