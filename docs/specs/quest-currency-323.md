# Quest currency tooltip: single-source projection (lane 323)

Base `origin/master` `dd082c277c`. Closes the open gap from
[tooltip-forever-322](tooltip-forever-322.md) Defect 2: the quest-log currency
hover published nothing unless the host supplied a separate tooltip result
map, even when the quest's entry reward/choice records existed.

The Forever quest-log choice reads (`GetNumQuestLogChoices`,
`GetQuestLogChoiceInfo`, `GetQuestLogChoiceInfoLootType`,
`GetQuestLogItemLink`) are registered for Forever in `f777582489`. The
Forever consumer call is VERIFIED in the pinned cache:
`Mainline/QuestInfo.lua:633` calls `GetNumQuestLogChoices(questID, true)`
when `QuestInfoFrame.questLog` is true, and `Mainline/QuestMapFrame.lua:1051`
displays the map rewards through `QUEST_TEMPLATE_MAP_REWARDS` under
`QuestMapFrame.DetailsFrame.RewardsFrameContainer.RewardsFrame`. The
simulator getters read the seeded entry records only; they fabricate no
currency or item rows.

## Decision

**VERIFIED:** the entry records are the single authoritative store.
`QuestLogEntry.currency_rewards` backs `C_QuestLog.GetQuestRewardCurrencies`
and `C_QuestInfoSystem.GetQuestRewardCurrencies` through one serializer
(`crates/sim-quests/src/c_api/quest_reward_currencies.rs`, [quest-reward-currency-panel](quest-reward-currency-panel.md));
`currency_reward_choices` backs `GetQuestRewardCurrencyInfo(…, true)` and the
choice loot-type reads. The host map
`SimState.quest_currency_tooltip_results` is deleted; no getter reads it. The
NPC dialog path keeps its active-dialog producer (progress rows for
`required`, entry records for `reward`/`choice`).

## Consumer ID mapping (VERIFIED)

Retail/Forever/PTR `Mainline/QuestInfo.lua` (caches):

- Reward currencies (`968–978`, `type="reward"`): `QuestInfo_SetUpRewardCurrency(questItem, i, …)`
  sets button ID `i`, the index in the reward currency list.
- Choice currencies (`766–806`, `type="choice"`): display uses the combined
  choice index `i` via `C_QuestLog.GetQuestRewardCurrencyInfo(questID, i, true)`,
  then the quest-log branch overwrites the button ID with a currency-only
  counter (`choiceCurrencyIndex`). The TODO at `773` notes the tooltip does
  not index like the display getter. Hover (`1293`) calls
  `GameTooltip:SetQuestLogCurrency(self.type, self:GetID())`, so the tooltip
  receives currency-only IDs from the quest log.
- NPC branch (`questLog` false): no ID reassignment, so `GetQuestCurrency`
  receives the combined index.

Projection: the quest-log getter maps a choice ID to the nth currency choice
in combined order (sorted combined keys); the NPC getter uses the combined
key directly. Required currencies use their own ordinal in
`QuestLogState.required_currencies` (new map, same shape as
`currency_reward_choices`).

The rejected 322b fallback mapped the quest-log ID straight to the combined
key, so for item+A+B hovering B returned A. This lane's mixed-choice tests
reject that mapping, a constant producer, and a no-op producer.

## Behavior

- `GetQuestLogCurrency(type, currencyIndex [, questID])`: selected quest when
  ID absent; case-folded selector; reward by ordinal, choice by
  currency-only ordinal, required by ordinal. Amount scaling unchanged
  (hundredths division only when Flags_0 bit 3 is set, truncating toward
  zero). Miss returns no values.
- `GetQuestCurrency(type, currencyIndex)`: unchanged routing (active dialog
  must match the selected quest and pass the reward-context check); reward
  and choice now read the dialog quest's entry records instead of the deleted
  host map; `required` prefers supplied progress rows and, INFERRED from
  the simulator code, falls through to `required_currencies` when no
  progress list exists.

## Claims

- VERIFIED: consumer ID assignment (cache lines above); miss returns zero
  values in the simulator (`unknown_getter_failure`); consumer evidence
  (pinned-cache caller `TooltipDataHandler.lua:558-559`) covers both
  getters. The two tooltip getters also have generated declarations
  (`TooltipInfoDocumentation.lua:745-747,780-782`, `MayReturnNothing` in
  the pinned Retail/PTR/Forever caches), as do
  `C_QuestLog.GetQuestRewardCurrencies`/`GetQuestRewardCurrencyInfo`
  (`QuestLogDocumentation.lua:493,508`); the four legacy globals listed
  above have no generated declarations and rely on consumer call sites.
- INFERRED: native tooltip indexing matches the button IDs the original Lua
  assigns; native required-currency record shape beyond the supplied rows.
- UNKNOWN: native miss arity; clean-room session `623b7b8c-…` was asked
  non-blocking and had not replied at implementation time.

## Tests

- `tests/tooltip_currency_r84.rs`: existing host-supplied cases re-seeded onto
  entry records with identical asserted outputs (selected/explicit quest,
  case folding, signed division, bit-3-clear passthrough, Forever line);
  `mixed_choice_hover_uses_currency_only_button_ids` (Retail) opens the
  real map path (`ToggleQuestLog` +
  `QuestMapFrame_OpenToQuestDetails`, which shows
  `detailsFrame.RewardsFrameContainer.RewardsFrame`) and hovers the real
  choice and reward buttons; the Forever test drives the real NPC opener
  (`C_GossipInfo.SelectActiveQuest`, readiness supplied through the
  `quest_readiness` entry model, dispatching `QUEST_COMPLETE`) and then the
  same real map opener. `forever_best_quality_item_reward_ignores_currency_choices`
  asserts the one-arg/`true` `GetNumQuestLogChoices` counts and the original
  `QuestUtils_GetBestQualityItemRewardIndex` consumer (fixed quality-3 reward
  wins, no error) plus the player-level quest item link.
  Neither test reparents buttons or forces ancestor alpha/visibility; each
  hover asserts the button's parent, `IsVisible`, and effective alpha.
  `quest_log_currency_absent_records_return_no_values` (Retail) first
  asserts a present record returns its currency, then asserts absent
  records return no values.
- `tests/tooltip_currency_r84/npc.rs`: NPC reward hover reads the entry
  record; no-dialog context returns no values.
- `tests/ptr_quest_currency_hover.rs`,
  `tests/ptr_quest_reward_currencies.rs`: PTR hovers read entry records.

## Out of scope

Vendor Lua changes; new reward stores beyond the required-currency map;
native miss-arity claims.
