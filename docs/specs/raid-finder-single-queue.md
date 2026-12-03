# Raid Finder single queue

Retail's original `Blizzard_GroupFinder/Shared/RaidFinder.lua:300–319` selects and submits a single wing through the legacy `JoinSingleLFG(category, dungeonID)` global. No generated declaration was found in the pinned Retail documentation.

## What it must do

- [ ] INFERRED: Selecting an eligible wing and clicking Join as Party queues exactly that wing and updates the original button. A second selected wing must queue its own ID.
- [ ] INFERRED: Unknown or level-ineligible dungeon IDs must not create a queue.

## How it works

- [LFG party slot](../wiki/systems/lfg-party-slot.md)

## Implementation inventory

- `src/c_api/c_lfg_info.rs`: single queue selection against the dungeon catalog.
- `src/lua_api/globals/battlefield_lfg_probes/queue.rs`: existing queue lifecycle and notifications.

## Tests asserting this spec

- `tests/lfg_queue_consumers.rs`: original Raid Finder selection and button.

## Known gaps (current cycle)

- Native single-wing eligibility and server acknowledgement are UNKNOWN pending R88h160.

## Out of scope

- Real server matchmaking.
