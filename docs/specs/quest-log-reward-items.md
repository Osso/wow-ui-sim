# Quest log item rewards (Retail)

## What it must do

- Retail `GetNumQuestLogRewards(questID)` returns the number of item rewards supplied for that quest's log entry, and zero for an unknown quest. An omitted quest resolves to the current selected quest-log entry.
- Retail `GetQuestLogRewardInfo(index, questID)` returns `name, texture, count, quality, isUsable, itemID` for a supplied reward. An omitted `questID` resolves to the selected entry. `itemID` is nil when the scenario supplies no item ID. An out-of-range index or unknown quest returns zero values.
- Other profiles keep their existing paths: Wrath uses its selected-quest legacy reads, and the remaining profiles that share this registration keep reporting zero rewards and five values.

- INFERRED: `ProcessQuestLogRewardFactions` prepares the selected log entry's supplied faction rewards in Retail as it does in Forever.

## Best-guess basis

VERIFIED: These legacy globals have no pinned API documentation. The selected Retail `Mainline/QuestInfo.lua:624–636` calls the no-argument reward count and faction preparation during original quest details display. The native faction preparation implementation is UNKNOWN. Retail consumers read `itemID` as the sixth value: `Blizzard_UIPanels_Game/Mainline/WorldMapFrame.lua:52`, `Blizzard_FrameXMLUtil/Mainline/QuestUtils.lua:1011` and `Blizzard_PVPUI/Mainline/Blizzard_PVPUI.lua:2562`. `GetNumQuestLogRewards(questID)` is read with a quest argument at `WorldMapFrame.lua:50` and `QuestUtils.lua:1009`.

## Known gaps

- No pinned consumer reads a seventh value; an item level is not published.
- Reward items are supplied scenario state, not server quest data.

VERIFIED (R88h240, Retail 70688): `GetQuestLogChoiceInfoLootType(choiceIndex[, questID])` reads the selected quest when the ID is omitted, and returns one number for a resolved one-based choice (item `0`, currency `1`). A missing choice returns no values. These numbers are not `Enum.LootSlotType`. INFERRED: The simulator reads supplied item and currency choices at their shared ordinal. A currency observation at the same ordinal replaces an item choice in the panel projection. The log reward gate must admit quests with only choices.
