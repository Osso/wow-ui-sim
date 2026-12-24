# Classic quest rewards

Reward getters of the stock quest frames of Mists, Era and Anniversary, over the quest reward state that Retail uses, and the reward spell tooltips of Wrath.

## What it must do

### Supplied state

- [ ] `A_Admin.SetQuestLogRewardItems(questID, items [, currencies])` supplies the fixed rewards of a quest on every client. A currency row is `{currencyID, name, texture, amount}`. It refuses an unknown currency and an amount below 1, and changes nothing. Without `currencies` the currency rows stay.
- [ ] `GetNumQuestLogRewards` and `GetQuestLogRewardInfo(index [, questID])` read the supplied item rows of the quest, or of the selected quest; the sixth return is the item ID.

### Currency rewards

| Getter | Clients | Returns |
|---|---|---|
| `GetNumQuestLogRewardCurrencies([questID])` | Mists, Era, Anniversary | count |
| `GetQuestLogRewardCurrencyInfo(index [, questID])` | Mists, Era, Anniversary | name, texture, amount, currencyID, quality |
| `GetNumRewardCurrencies()` | Mists | count of the dialog quest |
| `GetQuestCurrencyInfo(type, index)` | Mists | name, texture, amount, quality |
| `GetQuestCurrencyID(type, index)` | Mists | currencyID |
| `GetMaxRewardCurrencies()` | Mists | 4 (INFERRED) |

- [ ] A missing row returns nothing. The `required` type has no rows.
- [ ] Wrath stock frames call no currency getter, so Wrath has none.

### Values that the stock reward panel reads

- [ ] Mists: `GetRewardArenaPoints`, `GetQuestLogRewardArenaPoints`, `GetRewardTalentPoints` and `GetQuestLogRewardTalents` give the values of the selected quest, 0 by default.
- [ ] Era, Anniversary: `ProcessQuestLogRewardFactions` prepares the faction rows of the selected quest, as on Retail.

### Reward spell (Wrath)

- [ ] `SetQuestRewardSpell()` and `SetQuestLogRewardSpell()` show the reward spell of the dialog quest and of the selected quest, with `OnTooltipSetSpell`. A quest without a reward spell keeps the old content. Only the Wrath frames call them.

## Tests asserting this spec

- `tests/classic_quest_rewards.rs` (Mists, Era, Anniversary)
- `tests/wrath_world_trade/quest_tooltips.rs` (Wrath)

## Known gaps (current cycle)

- [ ] `GetNumQuestChoices` and `GetNumQuestLogChoices` return 0 on Mists, Era and Anniversary, so no supplied choice shows in the stock frames.
- [ ] `GetQuestItemInfo` returns the constant item ID 6948 as its sixth value on every client but Wrath. The classic frames do not read it.
- [ ] Era and Anniversary stock frames make no currency reward button (`Vanilla/QuestInfo.lua:786` is commented out).
- [ ] No `A_Admin` function supplies the reward spell of Wrath.
