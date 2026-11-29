# Quest log actions and rewards

Retail and Forever use a two-stage abandonment operation. `C_QuestLog.SetAbandonQuest` snapshots an eligible selected quest without removing it. `GetAbandonQuest` reads the marked ID (`0` means no mark, INFERRED from its non-nil numeric return and the existing quest-ID sentinel). `GetAbandonQuestItems` returns the marked quest's supplied item IDs, or nothing when there are none. `AbandonQuest` rechecks eligibility, removes the marked quest from active log and watch membership, clears its pending offer and mark, removes its explicitly designated quest-owned inventory items, then emits inventory and quest update events. Changing the selection does not change the marked quest.

`A_Admin.SetQuestAbandonItems(questID, jsonIDs)` supplies the list of item IDs that are destroyed on abandonment. Only an active quest accepts these IDs. The model does not infer ownership from ordinary item type or rarity.

`GetHeaderIndexForQuest` projects membership onto the existing single-header log. Unknown or removed quests have no header. `A_Admin.SetQuestMajorFactionRewards(questID, jsonPairs)` supplies ordered positive `(factionID, amount)` pairs for an active quest. `GetQuestLogMajorFactionReputationRewards` reads those rows; `DoesQuestAwardReputationWithFaction` checks both these and ordinary reputation rewards. Abandoning a quest removes its active reward records.

These are INFERRED best-guess behaviors from [SetAbandonQuest](https://warcraft.wiki.gg/wiki/API_C_QuestLog.SetAbandonQuest), [GetAbandonQuestItems](https://warcraft.wiki.gg/wiki/API_C_QuestLog.GetAbandonQuestItems), the pinned `QuestLogDocumentation.lua`, and `QuestMapFrame.lua` / `GameDialogDefs.lua`. The existing native-evidenced `CanAbandonQuest` predicate remains unchanged.
