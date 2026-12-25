# Classic battleground queue

Clients: Mists, Era, Anniversary.

- The stock minimap icon and queue status list show a joined battleground queue, and nothing for an empty queue slot.
- `GetMaxBattlefieldID()` reads the queue model on every client except Wrath. INFERRED: the value is 3, from `MAX_BATTLEFIELD_QUEUES = 3` (`Blizzard_Minimap/Classic/Minimap.lua:13`). Wrath has no such function: patch 4.3.0 added it.
- `GetBattlefieldInstanceExpiration` and `GetBattlefieldWinner` read the same model as on Retail. VERIFIED callers for an active battlefield: `Minimap.lua:446`, `Classic/PVPHelper.lua:123`.

## `GetBattlefieldStatus`

INFERRED: Mists, Era, Anniversary and Wrath return the order that their Classic files read:

`status, mapName, instanceID, levelRangeMin, levelRangeMax, teamSize, registeredMatch, eligibleInQueue, waitingOnOtherActivity, queueType, gameType, role, asGroup, shortDescription, longDescription`

- Callers: `Minimap.lua:297,378,511`, `QueueStatusFrame.lua:381`, `BattlefieldFrame.lua:131`, `UIParent.lua` (`asGroup` 13th). `QueueStatusFrame.lua:381` names the eighth value `registeredMatch` and does not use it.
- Wrath returns the first seven values. Its callers (`StaticPopup.lua:491`, `BattlefieldFrame.lua:237,364,599`) read no more.
- Retail, PTR and Forever return the Mainline order: `teamSize` third, `suspend` fifth.
- An empty slot returns `"none"`, an empty name and the default values.
- The queue model has no level range, team size, queue type, game type, role or description. These values are 0, false, nil or empty.

Classic also loads files that read the Mainline order: `PVPHelper.lua:80,120`, `QueueStatusFrame.lua:157,621,652,662,875` and, on Mists, `LFGList.lua:3430`. They read other fields there. INFERRED: this is stock behaviour. The visible effects:

- The menu of `QueueStatusFrame.lua:662` takes `instanceID` as the team size. The confirm menu has "Leave Queue" only when the queue is for the first available instance (`instanceID` 0).
- The same menu takes `role` as `isSoloQueue`. A role keeps "Leave Queue" enabled for a group member who is not the leader; without a role the button is disabled.
- `LFGList.lua:3430` also takes `role` as `isSoloQueue`. With a role, a waiting queue does not block the group list; without a role it does.

Test: `tests/classic_battlefield_queue.rs`.
