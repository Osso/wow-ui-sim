# Classic battleground queue

Clients: Mists, Era, Anniversary.

- The stock minimap icon and queue status list show a joined battleground queue, and nothing for an empty queue slot.
- `GetMaxBattlefieldID()` reads the queue model on every client except Wrath. INFERRED: the value is 3, from `MAX_BATTLEFIELD_QUEUES = 3` (`Blizzard_Minimap/Classic/Minimap.lua:13`). Wrath has no such function: patch 4.3.0 added it.
- `GetBattlefieldInstanceExpiration` and `GetBattlefieldWinner` read the same model as on Retail. VERIFIED callers for an active battlefield: `Minimap.lua:446`, `Classic/PVPHelper.lua:123`.

Test: `tests/classic_battlefield_queue.rs`.
