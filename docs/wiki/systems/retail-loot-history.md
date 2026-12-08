# Retail loot history

The original Loot Rolls panel displays host-supplied observations after the active roll card is gone. A local roll choice is not a history reply.

## Data flow

`A_Admin.EndLootRoll` keeps its existing roll-completion dispatch. Its optional Retail reply passes to `c_loot_history`, which validates it, stores it by encounter ID and loot list ID, and publishes both documented update events. The two IDs belong to the reply, not to the active card. The history query uses the simulation clock once observations exist. The original encounter dropdown and scroll box read the producer; no Blizzard script changes.

**VERIFIED (R88h210):** The keys are `encounterID` and `(encounterID, lootListID)`. Greed and Pass are distinct from NoRoll. Timer expiry does not establish record eviction. **INFERRED:** The simulator retains supplied observations for the session. It does not derive a winner, leader, roll value, or all-passed state from a choice. Native message and retention boundaries remain unknown.

## Sources

- [Loot history contract](../../specs/loot-history-observations.md) — selected TOC, documented events, and original-consumer test.

## See Also

- [[consumer-selection-and-red-proof]] — distinguish runtime-selected handlers from cache presence.
