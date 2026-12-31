# Island queue scenario

VERIFIED: Retail and Forever declare `C_IslandsQueue` in `IslandsQueueUIDocumentation.lua`; Forever lines 11, 15, 24, 33 and 52 declare the close, difficulty, capacity, weekly quest and reward-preload members. The Forever `Blizzard_IslandsQueueUI.toc` selects the LOD UI for standard and camelot.

## What it must do

- [x] INFERRED: `A_Admin.SetIslandsQueueScenario` supplies capacity, weekly quest ID and ordered difficulty rows. The original selector shows the matching group capacity label and the original weekly quest records the supplied quest.
- [x] INFERRED: calling the original preload method requests every supplied difficulty's preview quest in order. `A_Admin.GetIslandRewardRequests()` returns the pending local request sequence from that scenario.
- [x] INFERRED: the original close handler clears the IslandQueue interaction without clearing unrelated interactions.
- [x] INFERRED (Retail, PTR and Forever): `QueueForIsland(difficultyID)` records a local request for a supplied difficulty. The original `Blizzard_IslandsQueueUI.lua:201` calls it on queue click. `A_Admin.GetIslandQueueRequests()` reads the ordered requests. `IslandsQueueUIDocumentation.lua:42–50` declares the interface; native server acceptance and timing are UNKNOWN. The test `retail_visible_ui_audit6::island_queue_submits_selected_difficulties` exercises two distinct choices.

## How it works

- [C API boundary](../wiki/index.md)

## Implementation inventory

- `src/c_api/c_islands_queue.rs` — scenario model and getters.
- `src/c_api/c_player_interaction_manager.rs` — local interaction close.

## Tests asserting this spec

- `tests/player_requests.rs::original_island_queue_projects_supplied_scenario`
- `tests/player_requests.rs::original_island_queue_close_clears_only_its_interaction`

## Known gaps (current cycle)

- [ ] UNKNOWN: native reward-data response and delivery timing.

## Out of scope

- Native island queue matchmaking and rotation generation.
