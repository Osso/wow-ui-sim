# Classic battleground queue

Clients: Mists, Era, Anniversary; the battlemaster window also on Wrath.

- The stock minimap icon and queue status list show a joined battleground queue, and nothing for an empty queue slot.
- `GetMaxBattlefieldID()` returns the highest slot ID given out. VERIFIED (Mists): it is 0 before the first queue. VERIFIED (Retail), INFERRED (other clients): a new queue takes the lowest free ID from 1, and the number rises to it. INFERRED: the end of a queue does not lower it, so a slot at or below the maximum can be empty. Wrath has no such function: patch 4.3.0 added it.
- The simulator models one queue, so a join always takes slot 1. Host input can supply another slot; the maximum rises to it (`SimState::supply_battlefield_queue`).
- `GetBattlefieldPortExpiration(index)` returns the whole seconds left to enter, only for a slot in state `confirm`; otherwise 0. The host supplies the end (`BattlefieldQueue::expiration_deadline`). INFERRED unit: Wrath `BattlefieldFrame.lua:148` prints the value, and `Minimap.lua:424` gives it to `SecondsToTime`.
- `AcceptBattlefieldPort(index, accept)`: false for a slot without a queue, and for accept after the port expiration time ended; else true, in every state of the queue. An index that is not a number is the error `Usage: AcceptBattlefieldPort(id, accept)`. VERIFIED for Retail and Mists (answer 255), INFERRED for the other clients. True means "passed the local checks", not "port accepted".
- Simulator policy: `AcceptBattlefieldPort` changes the slot and sends the event at once. The native call does not write the slot; the server does it later, and the simulator models no server delay.
- Gaps of `AcceptBattlefieldPort`: the player checks with an error text (combat under a game rule on Mists, transport on Retail, fatigue on both) and the message `ERR_LFG_LEFT_QUEUE` with its sound after a decline. The simulator has no shared producer for these messages.
- VERIFIED (documentation): `UPDATE_BATTLEFIELD_STATUS` gives the slot. The stock `PVPReadyDialog` passes it to `GetBattlefieldStatus`.
- `GetBattlefieldInstanceExpiration` and `GetBattlefieldWinner` read the same model as on Retail. VERIFIED callers for an active battlefield: `Minimap.lua:446`, `Classic/PVPHelper.lua:123`.

## `GetBattlefieldStatus`

Mists, Era and Anniversary return 15 values. VERIFIED for Mists (answer 252), INFERRED for Era and Anniversary:

`status, mapName, instanceID, levelRangeMin, levelRangeMax, teamSize, registeredMatch, eligibleInQueue, waitingOnOtherActivity, queueType, gameType, role, asGroup, shortDescription, longDescription`

- The positions of `status`, `mapName`, `registeredMatch`, `queueType` and `role` are VERIFIED. The names of the other values are INFERRED from the callers: `Minimap.lua:297,378,511`, `QueueStatusFrame.lua:381`, `BattlefieldFrame.lua:131`, `UIParent.lua` (`asGroup` 13th). `QueueStatusFrame.lua:381` names the eighth value `registeredMatch` and does not use it.
- VERIFIED: an empty slot and an unknown number return `"none", nil, 0, 0, 0, 0, false, false, false, nil, nil, nil, nil, nil, nil`. An argument that is not a number is the error `Usage: GetBattlefieldStatus(id)`.
- `instanceID` is the instance that the player selected; 0 is the first available one.
- Mists: `JoinArena` and `JoinRatedBattlefield` queue the group for a rated match: `registeredMatch` is true and `queueType` is `"ARENA"` or `"BATTLEGROUND"` (VERIFIED strings, answer 534). `teamSize` is the size of the group for an arena and 0 for a battleground (INFERRED: the minimap menu shows each other size as an arena). The names "All Arenas" and "Rated Battleground" come from the rows 6 and 100 of `BattlemasterList` (INFERRED).
- `queueType` of an unrated queue is `"BATTLEGROUND"`. `gameType` is the text of the battleground record, nil without a record.
- The queue model has no level range, role, group flag or map texts. These values are 0, false or nil. The descriptions belong to the map, not to the battleground record, so they are nil. UNKNOWN: the native `role` when no role applies.
- The native states `locked` and `error` are not modeled.
- INFERRED: Wrath returns the first seven values. Its callers (`StaticPopup.lua:491`, `BattlefieldFrame.lua:237,364,599`) read no more, and they test `mapName` for nil.
- Retail, PTR and Forever return the Mainline order: `teamSize` third, `suspend` fifth, and an empty name for an empty slot.

Classic also loads files that read the Mainline order: `PVPHelper.lua:80,120`, `QueueStatusFrame.lua:157,621,652,662,875` and, on Mists, `LFGList.lua:3430`. They read other fields there. INFERRED: this is stock behaviour. The visible effects:

- The menu of `QueueStatusFrame.lua:662` takes `instanceID` as the team size. The confirm menu has "Leave Queue" only when the queue is for the first available instance (`instanceID` 0).
- The same menu takes `role` as `isSoloQueue`. A role keeps "Leave Queue" enabled for a group member who is not the leader; without a role the button is disabled.
- `LFGList.lua:3430` also takes `role` as `isSoloQueue`. With a role, a waiting queue does not block the group list; without a role it does.

## World PvP queues (Mists)

- `JoinWorldPVPQueue(isAuto, asGroup, battlefieldID)` joins the queue for an outdoor battlefield. Without an ID, or with 0, it accepts the last offer. Simulator policy: the server accepts at once, and `UPDATE_BATTLEFIELD_STATUS(1)` follows (INFERRED). VERIFIED (answer 535): the native call itself changes no slot and fires no event. It refuses add-on code ([protected calls](protected-globals.md)).
- `GetWorldPVPQueueStatus(index)`, VERIFIED (answer 535): index 1 or 2 gives seven values: status, area name or nil, ID, seconds left to enter (0 unless `confirm`), a number, milliseconds since a stored tick, a boolean. An empty slot gives `"none", nil, 0, 0, 0, present tick, false`. Another index gives no value. INFERRED: the stored tick of a joined queue is the time of the join. UNKNOWN: the meaning of the fifth and seventh value; they are 0 and false.
- The host sends an offer with `A_Admin.OfferWorldPVPQueue(battlefieldID, isAuto)`: the event `WORLD_PVP_QUEUE` or `BATTLEFIELD_AUTO_QUEUE` opens the stock popup, and `GetWorldPVPQueueMapName(isAuto)` gives its map name. INFERRED from `Classic/PVPFrameBase.lua:70-75` and `Classic/GameDialogDefs.lua:1604-1665`.
- The queue never reaches `confirm` or `active`, and has no end in the model.

## Battlemaster window

VERIFIED (wowless lists): Mists, Era and Anniversary have `C_PvP.GetSelectedBattlefieldIndex`, `C_PvP.SetSelectedBattlefieldByIndex`, `GetNumBattlefields`, `GetBattlefieldInstanceInfo` and `CanJoinBattlefieldAsGroup`. Retail, PTR and Forever do not have the first four. Only Era and Anniversary load `Classic/BattlefieldFrame.lua`.

- The host supplies the offer of the battlemaster (`SimState::battlemaster_offer`): battleground, instance IDs, group permission. Without an offer the window has only "First Available".
- INFERRED (`BattlefieldFrame.lua:32,102,119`): line 1 is "First Available" and is the default selection. Line `n + 1` is instance `n`. `GetNumBattlefields` does not count line 1.
- INFERRED: `GetBattlegroundInfo()` without an index returns the offered battleground. The window never sets `BattlefieldFrame.selectedBG`, and the wowless list has no argument for this function.
- `C_PvP.JoinBattlefield(id, asGroup, line)` queues for the instance of that line.

### Wrath

INFERRED from `FrameXML/BattlefieldFrame.lua:36-52,380-500,568-584` and `PVPBattlegroundFrame.lua:148,192`; no API list of Wrath is available.

- The global functions `GetSelectedBattlefield` and `SetSelectedBattlefield` count the lines from zero; line 0 is "First Available". `JoinBattlefield(line, asGroup)` queues for that line of the offered battleground.
- `RequestBattlegroundInstanceInfo(index)` selects the offered battleground. A different battleground has no instances until the host supplies them.
- `GetBattlefieldInfo()` returns `name, description, maxGroup, canEnter, isHoliday, isRandom`. `maxGroup` is not modeled (nil), and the description is the text of the battleground record.
- `GetRandomBGHonorCurrencyBonuses()` and `GetHolidayBGHonorCurrencyBonuses()` return zero amounts, which the window hides. The amounts are not modeled.

Tests: `tests/classic_battlefield_queue.rs`, `tests/wrath_battlemaster_window.rs`.
