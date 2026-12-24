# PvP match and queue observations

## Evidence

VERIFIED: the pinned Retail and Forever `Blizzard_APIDocumentationGenerated/PvpInfoDocumentation.lua` declare the same ten APIs at the lines below. The PTR declarations also match.

| API | Declaration | Original Retail consumer |
|---|---:|---|
| `C_PvP.GetArenaRewards` | 207 | `Blizzard_PVPUI/Mainline/Blizzard_PVPUI.lua:1409` |
| `C_PvP.GetRandomTrainingGroundArenaRewards` | 618 | same file:2920 |
| `C_PvP.GetRandomTrainingGroundBGRewards` | 631 | same file:2919 |
| `C_PvP.GetPostMatchCurrencyRewards` | 516 | `Blizzard_PVPMatch/PVPMatchResults.lua:281` |
| `C_PvP.GetPostMatchItemRewards` | 525 | same file:270 |
| `C_PvP.GetBattlefieldVehicleInfo` | 283 | `Blizzard_SharedMapDataProviders/VehicleDataProvider.lua:58` |
| `C_PvP.GetBattlefieldVehicles` | 300 | same file:31 |
| `C_PvP.GetBattlefieldFlagPosition` | 265 | `Blizzard_SharedMapDataProviders/BattlefieldFlagDataProvider.lua:43` |
| `C_PvP.GetAssignedSpecForBattlefieldQueue` | 240 | `Blizzard_QueueStatusFrame/Mainline/QueueStatusFrame.lua:1059` |
| `C_PvP.GetPVPActiveRatedMatchDeserterPenalty` | 479 | `Blizzard_StaticPopup_Game/Mainline/GameDialogDefs.lua:1145` |

VERIFIED: the Mainline PvP UI and queue TOCs select the listed scripts. The Standard PvP Match TOC selects the results XML, which loads its script. The Mainline WorldMap requires the shared providers, whose XML files select the flag and vehicle scripts. The game-dialog TOC selects the Mainline family file.

VERIFIED: Mists (52, 214) and Era/Anniversary (61, 223) declare `GetArenaRewards` and `GetRatedBGRewards` with the same results. The Mists consumer is `Blizzard_UIPanels_Game/Cata/PVPFrame.lua:778,801`; only the battlemaster event `BATTLEFIELDS_SHOW` opens that window, because the Mists `TogglePVPFrame` opens the queue window. Test: `tests/classic_chat_mail_pvp.rs`.

Gap: the Rated Battleground page of that window then calls the undocumented global `GetRatedBattleGroundInfo` (`PVPFrame.lua:806`), which the simulator does not have.

## Contract

INFERRED: rated arena offers are indexed by team size; an absent offer produces no results. The two random Training Grounds queues have independent offers. Each offer uses the existing honor, experience, items, currencies and role-shortage projection. `A_Admin.SetRatedPvpRewards` accepts the additional keys `arena`, `trainingGroundBg` and `trainingGroundArena`. Empty training offers follow the other reward caches.

INFERRED: post-match rewards return arrays, including empty arrays; item and currency rows preserve all documented fields. These are supplied match observations, not grants of inventory or currency.

INFERRED: active battlefield vehicle queries use the existing supplied map model with ordered lists and one-based indices (see [Mists vehicle contract](mists-battlefield-vehicles.md)). Flags are ordered logical records with a supplied texture and map-specific positions. The legacy count reports the active observation count. If a known flag has no position on the requested map, return nil coordinates and its texture so the original pin hides; an absent flag returns nil values.

INFERRED: the queue specialization belongs to the current queue record; a different queue index or no queued record returns nil. Replacing or clearing the queue clears the supplied specialization. The selected queue consumer treats the fifth `GetBattlefieldStatus` result as a boolean suspend flag, and reads elapsed and estimated queue milliseconds. The simulator supplies those from the same queue record. The leave dialog reads an optional supplied deserter penalty record; absent data returns nil.

UNKNOWN: native cache lifetimes, refresh events, visibility and secrecy rules, invalid flag texture return, queue assignment timing, and penalty calculation. No server values or events are invented. These are supplied-state projections, not a model of PvP server matchmaking or rewards settlement.

## Tests

`tests/visible_ui_pvp_match.rs` exercises the selected arena and training reward buttons, results frame, flag and vehicle providers, queue entry, and leave confirmation with distinct supplied values.

VERIFIED (TOC/source): Forever selects `Blizzard_PVPMatch/Camelot/PVPMatchResults.lua`, which has no reward display, and excludes `Blizzard_PVPUI` for Camelot. The shared reward tests on Forever therefore exercise the supplied API contract without claiming original UI coverage. Other selected Forever consumers use the common map, queue, and game-dialog scripts.
