# Locks of the dungeon finder

The stock messages (`LFGConstructDeclinedMessage`, `LFDConstructDeclinedMessage` on Wrath) tell why a dungeon is closed.

- `A_Admin.SetLfgQueueData(entries, locks)` supplies the locks on every client. A lock has `lfgID`, `reason` and `hideEntry`; `subReason1`, `subReason2`, `reasonText` and `roleID` are optional. The default is no lock.
- A lock without `roleID` closes the dungeon for the player. `C_LFGInfo.GetLFDLockStates` lists these locks. On Wrath `GetLFDChoiceLockedState` returns them by dungeon ID.
- `GetLFDLockPlayerCount()` counts the group with the player. INFERRED from the stock loop, where member 1 is the player.
- `GetLFDLockInfo(dungeonID, member)` returns name, reason, two sub reasons, nil and the server text. INFERRED: without a supplied lock the level range of the dungeon row gives `LevelTooLow` or `LevelTooHigh`, else `None`. An absent member gives six nil values.
- `GetLFDRoleLockInfo(dungeonID, roleID)` lists the locks with that `roleID` as `reason_id`, `sub_reason` and `reason_string`.

Test: `tests/lfd_random_globals.rs`. UNKNOWN: the number of members that the client reports before the server answered.
