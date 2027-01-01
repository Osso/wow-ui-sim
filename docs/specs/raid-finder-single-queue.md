# Raid Finder single queue

Retail's original `Blizzard_GroupFinder/Shared/RaidFinder.lua:300–319` selects and submits a single wing through the legacy `JoinSingleLFG(category, dungeonID)` global. No generated declaration was found in the pinned Retail documentation.

## What it must do

- [ ] INFERRED: Selecting an eligible wing and clicking Join as Party queues exactly that wing and updates the original button. A second selected wing must queue its own ID.
- [ ] VERIFIED (R88h160, native 70688): The two arguments pass a numeric predicate; the converted category is 1–8. Unknown or category-mismatched IDs return no values and do not join. INFERRED: The catalog and level check determine local eligibility.

## How it works

- [LFG party slot](../wiki/systems/lfg-party-slot.md)

## Implementation inventory

- `src/c_api/c_lfg_info.rs`: single queue selection against the dungeon catalog.
- `crates/sim-social/src/lua_api/globals/battlefield_lfg_probes/queue.rs`: existing queue lifecycle and notifications.

## Tests asserting this spec

- `tests/lfg_queue_consumers.rs`: original Raid Finder selection and button.

## Known gaps (current cycle)

- R88h160 did not establish the native setting gate outside categories 4–6, numeric coercion, category mapping or server acknowledgement timing. The existing local queue lifecycle is INFERRED, not evidence of native acceptance.

## Out of scope

- Real server matchmaking and the separate `LeaveSingleLFG` command.
