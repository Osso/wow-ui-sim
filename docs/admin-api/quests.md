# Quests

`A_Admin` functions are simulator-only, not native WoW APIs.

## SetQuestPortraitGiver

`A_Admin.SetQuestPortraitGiver(questID, displayID, text, name, mountDisplayID[, modelSceneID])` supplies the portrait presentation for a quest. Pass nil for `displayID` to remove it. INFERRED (R88h82): `C_QuestLog.GetQuestLogPortraitGiver(index?)` projects the supplied record for the selected quest or requested log index; a missing record returns no values. Display ID zero suppresses the portrait; the original consumer treats -1 as the player model. Retail/PTR/Forever `QuestLogDocumentation.lua:457–474`.

## SetQuestTimer

Every client: `A_Admin.SetQuestTimer(questID, seconds)` supplies a timer limit in seconds for the consumers of `C_QuestLog.GetTimeAllowed`, `C_QuestLog.GetQuestTimers` (PTR, Forever), `GetQuestLogTimeLeft` and `GetQuestTimers` (classic clients). Call with `nil` for `seconds` to clear that quest's timer. The timer starts or resets at the current simulator clock time. Each change fires `QUEST_LOG_UPDATE` synchronously, so the loaded Blizzard quest-timer frame refreshes through its event handler. The API shape for `GetQuestTimers` and `QuestTimerInfo` is declared in Forever's pinned `Blizzard_APIDocumentationGenerated/QuestLogDocumentation.lua` (lines 540 and 1620). Timer countdown and setter behavior are INFERRED (R88fr; native evidence pending).

## SetMinimapQuestBlobInside

Retail, PTR and Forever: `A_Admin.SetMinimapQuestBlobInside(questID, inside)` supplies a boolean containment observation for the quest. It does not emit an event or calculate geometry. An unsupplied quest uses the simulator's false scenario default; the native default is unknown. See the [contract](../specs/minimap-quest-blob-observation.md).

## Host quest scenario

`WowLuaEnv::supply_quest_scenario(QuestScenario)` replaces ordered rich log rows, the independent acceptance-ID list, map-task rows, completion history, cached descriptions and objective progress before addon loading. It initializes ordinary watch membership from the supplied rich rows. IDs must be positive and unique within each list; acceptance IDs must identify rich rows. An explicitly empty map-task list has no map tasks. The caller supplies synthetic or observed state explicitly; it does not change the profile's shipped defaults.

## Quest sharing

Forever only: `A_Admin.SetQuestShareFlags(questID, flags)` supplies the quest flags for an existing log entry. `A_Admin.GetLastQuestShareRequest()` returns the last locally submitted quest ID, or `nil` before a submission. See the [Quest Details contract](../specs/forever-audit9-controls.md#social-and-quest-controls).

## SetQuestLogEntry

`A_Admin.SetQuestLogEntry(questID, title, isComplete)` adds a clean ordinary quest row or updates the title and completion flag of an existing row. It does not add a watch or fire an event. Use `C_QuestLog.AddQuestWatch` and the relevant client event to drive the original tracker.

Retail and Forever: `A_Admin.SetQuestRewardFavor(questID, amount, cycleCappedAmount)` supplies separate finite, nonnegative amounts for the [quest favor query](../specs/quest-reward-favor.md). It does not grant a reward or calculate the cap.

Retail and Forever: `A_Admin.SetQuestMapSnapshot(json)` replaces the supplied map snapshot and clears its quest-line request cache. Omitted collections are empty. `offers` holds map/start position, quest and line IDs, and presentation flags; `lines` is keyed by line ID and holds `questIDs`, optional `name`, and optional `complete`. `races` maps each map ID to ordered records with `id`, `name`, `x`, `y`, and `atlas`. `threatMaps` is an ordered array of map IDs, `invasions` maps map IDs to active invasion IDs, and `bountyCriteria` maps each bounty ID to its matching quest IDs. See [quest map provider inputs](../specs/quest-map-provider-inputs.md).

## Reward money, XP, honor, profession points, title and text

Every client. Each setter takes the quest ID first, then the value. The values belong to the quest ID: the quest does not have to be in the log. A setter does not add a quest, grant a reward or fire an event. A quest ID that is not positive raises an error.

| Setter | Read by | Without input |
|---|---|---|
| `A_Admin.SetQuestRewardMoney(questID, copper)` | `GetQuestLogRewardMoney`, `GetRewardMoney` | `0` |
| `A_Admin.SetQuestRewardXP(questID, totalXP, baseXP)` | `GetQuestLogRewardXP` (both values), `GetRewardXP` (total) | `0, 0` |
| `A_Admin.SetQuestRewardTitle(questID, title)`; `nil` removes the title | `GetQuestLogRewardTitle`, `GetRewardTitle` | `nil` |
| `A_Admin.SetQuestRewardHonor(questID, honor)` | `GetQuestLogRewardHonor`, `GetRewardHonor` | `0` |
| `A_Admin.SetQuestRewardSkillPoints(questID, name, iconFileID, points)`; a `nil` name removes the points | `GetQuestLogRewardSkillPoints`, `GetRewardSkillPoints` | nothing |
| `A_Admin.SetQuestRewardText(questID, text)` | `GetRewardText` | `""` |

The `GetQuestLog*` readers use their optional quest ID, else the selected quest. The other readers use the quest of the NPC window: the pending offer, else the open reward or progress dialog, else the selected quest. Wrath seeds 1500 copper for quest 80001.

## SetQuestDetails

Every client: `A_Admin.SetQuestDetails(questID, details)` replaces the presentation record of a quest. The quest does not have to be in the log, and no event fires. Every field is optional: `suggestedGroupSize`, `completionText`, `waypointText`, `isSequenced`, `isThreat` and `theme` with the strings `background`, `seal`, `signature` and `poiIcon` (all four, atlas names except the signature). A wrong type raises an error and changes nothing. See [quest details](../specs/quest-details.md).

## NPC greeting text

`A_Admin.OpenQuestNpc(questID, title, greeting)` and `A_Admin.OpenMultiQuestNpc(questID, title, greeting)` take an optional greeting. `GetGreetingText` and `C_GossipInfo.GetText` read it. Without it, the text is "How can I help you, adventurer?".

These two openers and `A_Admin.CloseQuestNpc()` first close an open quest giver: `QUEST_FINISHED` comes before the event of the new NPC.

## SetQuestRecordFlags

Every client: `A_Admin.SetQuestRecordFlags(questID, flags)` supplies the flags of a quest record. Mask 8192 makes `QuestFlagsPVP` true for an offer of that quest when the player PvP gate is clear (VERIFIED for Retail, INFERRED for Wrath and Classic).

## SetQuestLogRewardItems

Every client: `A_Admin.SetQuestLogRewardItems(questID, items [, currencies [, spell]])` replaces the reward-item rows on an existing rich quest-log entry. Each row requires `name`, `texture`, positive `count`, `quality` from 0 through 7, and boolean `isUsable`; optional `itemID` must be positive when present. A currency row is `{currencyID, name, texture, amount}`; without `currencies` the currency rows stay. Only Wrath reads `spell`, the reward spell: `{spellID, name, texture, isTradeSkill, isLearned}` with a positive `spellID` and a non-empty `name` and `texture`; without `spell` the reward spell stays. Invalid rows or an unknown quest ID raise an error before any row changes. The setter only changes the supplied quest-log model. It does not grant items or fire events.

## SetQuestCalling

Retail and Forever: `A_Admin.SetQuestCalling(questID, calling)` supplies the calling-membership observation for a positive integral quest ID; `calling` must be a boolean. False removes membership. Unsupplied IDs return false in `C_QuestLog.IsQuestCalling`. The observation does not create a quest, infer classification, or emit an event. See [world service observations](../specs/world-service-observations.md).

## SetQuestGroupCreatable

`A_Admin.SetQuestGroupCreatable(questID, canCreate)` supplies the result returned by `C_LFGList.CanCreateQuestGroup` for that quest ID. An unset ID returns `false` (**INFERRED**, R88g8; native evidence is pending). The setter stores only host-supplied quest capability state; it does not create a listing or alter party state.

## SetQuestLogSpecialItem

`A_Admin.SetQuestLogSpecialItem(questLogIndex, itemID)` supplies the quest-log special item used by `GetQuestLogSpecialItemInfo`; pass `nil` to clear the item at that index. A supplied item returns `(nil, itemID, nil, false)`; an unset index returns no values. The setter stores only host input and does not load or create an inventory item.

## SetQuestObjectives

Retail, Forever, Mists, Era and Anniversary: `A_Admin.SetQuestObjectives(questID, rows, percentage?)` replaces
an existing active rich quest's ordered objective snapshot. Rows supply `text`,
`type`, boolean `finished`, nonnegative integer `numFulfilled`/`numRequired` and
optional positive integer `criteriaID` and boolean `optional`, which marks the text and lets the quest be complete without it; percentage is optional finite 0–100.
Returns changed-state boolean; invalid typed data errors before mutation. It does
not infer progress, grant rewards or create membership. Identical input is inert.
[Contract](../specs/quest-objective-progress.md) owns projections, declared bootstrap
cardinality and committed-before-notify behavior. Both-profile behavioral RED is
recorded; producer GREEN remains pending.

## SetQuestAbandonItems

Retail, Forever, Wrath, Mists, Era and Anniversary: `A_Admin.SetQuestAbandonItems(questID, jsonIDs)`
supplies the item IDs that abandonment of an active quest destroys, for example `'[6948]'`.
[Retail contract](../specs/quest-log-actions.md), [Wrath and Classic contract](../specs/wrath-quest-abandon.md).

## SetQuestProgressRequirements

Every client: `A_Admin.SetQuestProgressRequirements(questID, requirements)` supplies progress text, required money, ordered item and currency rows, required-item visibility, and turn-in portrait inputs for an existing active quest. All top-level fields are required: `money`, `hideRequiredItems`, `text`, `portraitDisplayID`, `portraitName`, `portraitText`, `items`, and `currencies`. Money and portrait display ID are nonnegative integers; the visibility fields are booleans; text and portrait names are strings. Each item row has string `name` and `texture`, positive integer `requiredAmount`, boolean `hidden`, and an optional positive `itemID`. Without `itemID` the row has no item link. Each currency row has positive integer `currencyID` and `texture`, string `name`, nonnegative integer `quality`, and positive integer `requiredAmount`. Returns `true` only when valid input changes the stored snapshot; invalid data errors before mutation, and identical data returns `false`. It does not discover requirements or grant items, currency, money, or rewards. [Contract](../specs/quest-progress-requirements-empty.md) covers the original Blizzard progress-panel consumer and proof boundary.

## SetQuestRequiredMoney

Every client: `A_Admin.SetQuestRequiredMoney(questID, copper)` supplies only the required money of a
quest, also of a quest that is only offered. `GetQuestMoneyToGet` returns it on the progress and reward
panels of that quest. `GetQuestLogRequiredMoney([logRow])` (Classic) and `C_QuestLog.GetRequiredMoney([questID])`
return the same value; without an argument they read the selected quest. A later
`SetQuestProgressRequirements` replaces it. Turn-in takes no money.

## SetQuestReadiness

Retail/Forever only: `A_Admin.SetQuestReadiness(questID, ready, autoComplete)`
supplies active completion for non-objective conditions and configures opt-in
completion notification. Unknown/failed rows are rejected; permanent history is
independent. Nonempty later objective snapshots replace supplied completion.
A first ready opted-in state notifies once per active lifetime; it never turns in
or grants rewards. [QL-2 contract](../specs/quest-readiness-dialog.md) owns dialog
eligibility, committed-before-notify projections and proof boundaries.

## TurnInSelectedQuest

```lua
local changed = A_Admin.TurnInSelectedQuest()
```

Turn in the selected existing rich quest row only when complete and not failed. Returns `true` on commitment; `false` for absent/invalid selection, missing row, incomplete or failed quest. Select through existing `SelectActiveQuest`, `C_GossipInfo.SelectActiveQuest` or quest-log selection paths. Completion must already be supplied in the simulator model; this endpoint does not progress objectives.

Commit removes active rich/light membership and modeled Forever ordinary-watch metadata, records existing completion history, clears the consumed selection/matching pending offer and current matching gossip rows. Unrelated offers/membership/history remain. Original synchronous listeners then receive `QUEST_TURNED_IN(questID, 0, 0)`; zero XP/money is explicit simulator policy, not a native reward amount. No inventory/currency/reward grants occur. Repeating the call or reselecting the removed quest returns `false` without an event.

Task active/map/time projections suppress completion-history IDs; catalog metadata is not erased. [Owning contract and proof status](../specs/quest-turn-in-model.md) distinguish supplied-model fixtures from native behavior and current integration evidence.

Proof status: producer committed as `b5dd5947a`; GREEN has not been run. Tests were authored in `96ba1ba4d`; receipt snapshot `b7e380f2` is not the test-authoring commit or executed runtime source. Accepted shared Retail RED is 0 PASS/3 FAIL, exit 101, against retained pre-producer source `bbeac6213`; later assertions remain unreached. The fourth, Forever-only watch/event-order/reentry/repeat case was not executed. See the owning contract for receipt and accepted audit paths.

## Quest-giver requests (every client but Wrath)

`A_Admin.SetQuestAutoLaunched(questID, launched)` makes `DeclineQuest` of that quest close the quest giver at once. `CloseQuest`, `DeclineQuest` and their events: [contract](../specs/quest-giver-close.md).

`AcceptQuest()` accepts the offer selected with `C_GossipInfo.SelectAvailableQuest`: it adds the quest to the log, then fires `QUEST_ACCEPTED` and closes the quest giver. The payload is `logRow, questID` on Mists, Era and Anniversary, and `questID` on Retail, PTR and Forever. On Mists, Era and Anniversary, accept and turn-in also send `UNIT_QUEST_LOG_CHANGED("player")` and `QUEST_LOG_UPDATE`. `DeclineQuest()` sends a request that is answered at the next tick. `GetQuestReward(choice)` claims the open reward dialog (`C_GossipInfo.SelectActiveQuest` on a ready quest): it turns the quest in like `TurnInSelectedQuest`, then fires `QUEST_TURNED_IN(questID, 0, 0)` and closes the quest giver. Without a request to answer, the functions do nothing. Event order and the closed dialog are INFERRED (R-ag10-8). Wrath has its own quest requests.

### A_Admin.SetQuestRewardChoices(questID, items)

Every client, Wrath included. Same rows and validation as `SetQuestLogRewardItems`, stored as the reward choices of an existing quest. When a quest has choices, `GetQuestReward` needs a choice from 1 to the number of choices; any other value changes nothing (INFERRED, R-ag10-8).

### Legacy reward reads

`A_Admin.SetQuestRewardChoices(questID, rows)` also supplies the legacy
`GetQuestLogChoiceInfo(index, questID)` row and the `GetNumQuestLogChoices` count.
`GetQuestItemInfo(type, index)` and `GetQuestItemLink(type, index)` read the selected
quest for `reward`, the open reward dialog for `choice` and the open progress dialog
for `required`. `GetQuestLogItemLink(type, index, questID)` reads the given or selected
quest. All read the same rows. No link is supplied when the row has no item ID.
INFERRED (R-ag10-18).

## SetCallingsUnlocked

Retail and Forever: `A_Admin.SetCallingsUnlocked(unlocked)` supplies a boolean observation for `C_CovenantCallings.AreCallingsUnlocked`. It defaults to false, does not generate calling records, and does not emit events. INFERRED (R88h116): membership and service eligibility are separate observations. VERIFIED `CovenantCallingsDocumentation.lua:11` declares this query; Retail ObjectAPI Mainline TOC:18 selects `Mainline/CovenantCalling.lua:77–96`, whose updater reads it when `COVENANT_CALLINGS_UPDATED` arrives.
