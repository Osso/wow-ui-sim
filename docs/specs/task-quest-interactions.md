# Task quest interactions and indexed rewards

Retail, PTR and Forever expose the shared quest and task queries in the pinned `QuestLogDocumentation.lua` and `QuestTaskInfoDocumentation.lua`. Hosting an active task and hosting its reward data are separate inputs.

## What it must do

- [ ] INFERRED: Add an available world quest in insertion order. Omission selects Manual; Automatic can be promoted in place. Reject duplicates, ordinary or completed quests, and changes that exceed the published caps. Removal affects only the requested watch. VERIFIED (R88h172): the published caps are one automatic and five manual watches; native rejection versus eviction is UNKNOWN.
- [ ] INFERRED: Return the supplied unsigned squared distance and continent result for the requested quest, or no values when it is not supplied. Return the supplied task map ID independently from the normalized map position.
- [ ] INFERRED: Project the one-based reward index from the guaranteed list or use the supplied mixed-choice ordinal for currency choices. Use resident currency metadata for file ID and quality, and return `nil` for a missing index or metadata.
- [ ] INFERRED: Return the ordered supplied threat quest IDs. Keep the nearby map, bounty-display relation and active-state predicates independent.
- [ ] INFERRED: Preload a deferred, known task reward once. Make it readable by `HaveQuestRewardData`. Do not create data for an unknown quest or emit the unrelated `QUEST_DATA_LOAD_RESULT` event.

## How it works

- [Original task and gossip consumers](../wiki/investigations/consumer-selection-and-red-proof.md#retail-task-quests-and-gossip-option-consumers)
- [Quest map provider inputs](quest-map-provider-inputs.md)
- [Quest reward currency presentation](quest-reward-currency-panel.md)

## Implementation inventory

- `crates/sim-quests/src/c_api/task_quest.rs`: task catalog, distance, and cache projections.
- `src/c_api/c_quest_log_watches.rs`: ordered watch membership.
- `crates/sim-quests/src/c_api/quest_reward_currencies.rs`: indexed reward projection.
- `src/c_api/quest_map_observations.rs`: supplied threat and bounty-display inputs.

## Tests asserting this spec

- `tests/task_quest_interactions.rs`: original TutorialFrame, QuestUtil, objective tracker, World Map and Housing Dashboard consumers; shared contract tests for indexed currency and world watches.

## Known gaps (current cycle)

- [ ] UNKNOWN: native eviction policy, no-op return and event order, native coordinate selection, and reward-cache scheduling.

## Out of scope

- Threat or bounty progression, reward grants, and 3D display.
