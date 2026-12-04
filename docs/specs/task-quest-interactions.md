# Task quest interactions and indexed rewards

Retail, PTR and Forever expose the shared quest and task queries in the pinned `QuestLogDocumentation.lua` and `QuestTaskInfoDocumentation.lua`. Hosting an active task and hosting its reward data are separate inputs.

## What it must do

- [ ] INFERRED: Add an available world quest to the world watch list in insertion order. Omission selects Manual; Automatic can be promoted in place. Reject duplicate/no-op changes and reject ordinary or completed quests. Removal affects only the requested watch. Publish the resulting membership through the existing watch queries and notification.
- [ ] INFERRED: Return the supplied squared world distance and continent result for the requested quest, or no values when it is not supplied. Return the supplied task map ID independently from the normalized map position.
- [ ] INFERRED: Project the one-based reward index from the guaranteed list or the separate supplied currency choices. Use resident currency metadata for file ID and quality, and return `nil` for a missing index or metadata.
- [ ] INFERRED: Return the ordered supplied threat quest IDs. Keep the nearby map, bounty-display relation and active-state predicates independent.
- [ ] INFERRED: Preload a deferred, known task reward once. Make it readable by `HaveQuestRewardData`, and notify existing quest-data listeners. Do not create data for an unknown quest.

## How it works

- [Quest map provider inputs](quest-map-provider-inputs.md)
- [Quest reward currency presentation](quest-reward-currency-panel.md)

## Implementation inventory

- `src/c_api/task_quest.rs`: task catalog, distance, and cache projections.
- `src/c_api/c_quest_log_watches.rs`: ordered watch membership.
- `src/c_api/quest_reward_currencies.rs`: indexed reward projection.
- `src/c_api/quest_map_observations.rs`: supplied threat and bounty-display inputs.

## Tests asserting this spec

- `tests/task_quest_interactions.rs`: original TutorialFrame, QuestUtil, objective tracker, World Map and Housing Dashboard consumers; shared contract tests for indexed currency and world watches.

## Known gaps (current cycle)

- [ ] UNKNOWN: native list capacity, no-op return and event order, native coordinate selection, choice-index rules and reward-cache scheduling.

## Out of scope

- Threat or bounty progression, reward grants, and 3D display.
