# Quest log item rewards (Retail, PTR and Forever)

## What it must do

- `GetNumQuestLogRewards(questID)` returns the number of item rewards supplied for that quest's log entry, and zero for an unknown quest. An omitted quest resolves to the current selected quest-log entry.
- `GetQuestLogRewardInfo(index, questID)` returns `name, texture, count, quality, isUsable, itemID` for a supplied reward. An omitted `questID` resolves to the selected entry. `itemID` is nil when the scenario supplies no item ID. An out-of-range index or unknown quest returns zero values.
- Other profiles keep their existing paths: Wrath uses its selected-quest legacy reads, and the remaining profiles that share this registration keep reporting zero rewards and five values.

- INFERRED: `ProcessQuestLogRewardFactions` prepares the selected log entry's supplied faction rewards on all three profiles. PTR `C_QuestLog.GetQuestLogMajorFactionReputationRewards` reads separate major-faction rows by explicit active quest ID. No PTR abandonment or admin methods are added.
- PTR 70493 `Mainline/QuestInfo.lua:518–552,630–643,950–965` consumes the selected quest, fixed rewards and faction queries. `tests/ptr_quest_log_hover.rs` exercises the map rewards template and `tests/ptr_quest_reward_factions.rs` checks both faction sources directly. The PTR panel gate requires fixed items or currencies; major-faction rewards alone do not open it.

## Best-guess basis

VERIFIED: These legacy globals have no pinned API documentation. The selected Retail `Mainline/QuestInfo.lua:624–636` calls the no-argument reward count and faction preparation during original quest details display. The native faction preparation implementation is UNKNOWN. Retail consumers read `itemID` as the sixth value: `Blizzard_UIPanels_Game/Mainline/WorldMapFrame.lua:52`, `Blizzard_FrameXMLUtil/Mainline/QuestUtils.lua:1011` and `Blizzard_PVPUI/Mainline/Blizzard_PVPUI.lua:2562`. `GetNumQuestLogRewards(questID)` is read with a quest argument at `WorldMapFrame.lua:50` and `QuestUtils.lua:1009`.

## Known gaps

- PTR assigns results seven and eight to item level and context flags. The simulator supplies neither.
- Reward items are supplied scenario state, not server quest data.

VERIFIED (R88h240, Retail 70688): `GetQuestLogChoiceInfoLootType(choiceIndex[, questID])` reads the selected quest when the ID is omitted, and returns one number for a resolved one-based choice (item `0`, currency `1`). A missing choice returns no values. These numbers are not `Enum.LootSlotType`. INFERRED: The simulator reads supplied item and currency choices at their shared ordinal. A currency observation at the same ordinal replaces an item choice in the panel projection. The Retail log reward gate must admit quests with only choices. PTR still reports zero choices.
