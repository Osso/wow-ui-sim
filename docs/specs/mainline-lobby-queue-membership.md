# Mainline lobby queue membership

This spec covers host-supplied lobby queue observations and the original UI that reads them. See [mainline lobby queue capability](mainline-lobby-queue-capability.md) for the separate entry capability.

Mists, Era and Anniversary have only `IsInQueue()` (VERIFIED, API lists of the clients); it reads the same state.

## Retail evidence

- VERIFIED: Retail `LobbyMatchmakerInfoDocumentation.lua:61–68` declares `IsInQueue()` as a boolean. The mainline PVP UI TOC selects `Mainline/Blizzard_PVPUI.lua:2417–2433`, which displays Join or Leave according to the query. Forever excludes Camelot from the PVP UI TOC.
- INFERRED: `A_Admin.SetMainlineLobbyQueued(bool)` supplies the current membership snapshot on Retail, independently of mainline entry capability and event realm queue flags. The initial empty scenario is not queued.
- VERIFIED (declarations): Retail `LobbyMatchmakerInfoDocumentation.lua:11,25,34,52,70,125–128` declares abandonment, playlist, state, start time, response, and queue states.
- INFERRED: `A_Admin.SetMainlineLobbyQueueDetails(playlist, state, startTime, active)` supplies independent queue observations. Original queue and proposal panels read the snapshot. The response is readable through `A_Admin.GetMainlineLobbyQueueResponse()`.
- VERIFIED (R88h188, Retail 70688): On enabled abandon, active and state clear, playlist and start time remain, and the local abandoned event fires. Declining a pop clears active, state and start time and emits the event before recording the response. Accepting does not clear these stores. (r88h310 does not establish clearing the start timestamp on abandon.)

## Forever consumer selection and registration

- VERIFIED (local TOC and source): Forever selects `[Family] = Mainline` and `[Game] = Camelot` (`src/toc/mod.rs:91–111`). `Blizzard_QueueStatusFrame.toc:5–8` selects the Mainline Lua and XML and the Camelot overrides, not the Mainline overrides. `Mainline/QueueStatusFrame.xml:178` binds the public `QueueStatusFrame` to `QueueStatusFrameMixin`.
- VERIFIED (local TOCs): `Blizzard_PVPUI.toc:9`, `Blizzard_GroupFinder.toc:10`, and `Blizzard_Collections.toc:30` exclude Camelot from the PVP UI, Group Finder, and Shared Pet Collection Lua path, respectively. Those paths and the Retail proposal popup are not Forever proof for this spec.
- VERIFIED (simulator source): `src/lua_api/globals/missing_surface.rs` and `src/lua_api/globals/admin.rs` call the lobby registration for Retail and Forever. `crates/sim-system/src/c_api/c_lobby_matchmaker_info.rs` registers `IsInQueue`, `GetCurrQueuePlaylistEntry`, `GetCurrQueueState`, `GetQueueStartTime`, `GetQueueFromMainlineEnabled`, `EnterQueue`, `AbandonQueue`, and `RespondToQueuePop` in `C_LobbyMatchmakerInfo`. VERIFIED (r88h310 answer:9-10): all eight members are registered in both builds; `EnterQueue(playlistEntry)` reads the entry and calls an opaque queue-entry helper whose observable effect is UNKNOWN (answer:62,69) — the simulator registers the member only and records no queue membership from it. The same module registers the `A_Admin` observations described below.

## Forever host observations and expected UI behavior

- VERIFIED (simulator source): `A_Admin.SetMainlineLobbyQueueEnabled(bool)` sets the capability returned by `GetQueueFromMainlineEnabled()`, independently of membership. `A_Admin.SetMainlineLobbyQueued(bool)` sets membership and selects `Queued` or `None`. `A_Admin.SetMainlineLobbyQueueDetails(playlist, state, startTime, active)` replaces the snapshot, supplies `active` independently of `state`, and resets the recorded response to `nil`. `A_Admin.GetMainlineLobbyQueueResponse()` reads the locally recorded choice, not a server result.
- VERIFIED (Forever UI source): `QueueStatusFrame:Update()` reads membership and playlist, then the Plunderstorm setup reads start time and state (`Mainline/QueueStatusFrame.lua:333–348,647–675`). Inspect the active entries by `Title:GetText() == WOW_LABS_PLUNDERSTORM_CATEGORY`; `GetEntry()` acquires another entry and is not an inspection method (`:283–286`). `queuedTime` stores the supplied start time, not elapsed time (`:876–880`).
- [x] VERIFIED (Forever simulator): With active Solo/Proposed at start time `30`, `Update()` must show one matching entry with `SubTitle` = `FRONT_END_LOBBY_SOLOS`, `Status` = `QUEUED_STATUS_PROPOSAL`, and `queuedTime` = `30`. With active Duo/Suspended at `120`, it must show one matching entry with `FRONT_END_LOBBY_DUOS`, `QUEUED_STATUS_SUSPENDED`, and `120`. Direct calls to `QueueStatusEntry_SetUpPlunderstorm` do not cover the membership or playlist reads.
- [x] VERIFIED (Forever simulator): The original `WOW_LABS_LEAVE_QUEUE` menu callback calls `AbandonQueue()` without a button enable predicate (`Mainline/QueueStatusFrame.lua:33–40,1313–1318`). With the host capability disabled, the callback must leave the snapshot unchanged and emit no abandon event. With it enabled, the simulator must clear membership and state, retain playlist and start time, and emit `LOBBY_MATCHMAKER_QUEUE_ABANDONED`; after `Update()`, no matching entry must remain. The game rule gates the action, not the button.

## Test and evidence limits

- VERIFIED: Both `tests/forever_lobby_queue_consumer.rs` cases passed on `e8c6a8e7cc`. They preserve existing simulator behavior, not native server behavior.
- VERIFIED (Forever 70707, F31-1 handoff citing R88h274): The global secret toggle governs pop-response inputs and the playlist, state, mainline-capability, and membership outputs. This does not establish that every result is secret. Start-time secrecy is UNKNOWN.
- UNKNOWN: Native Forever pop and abandon transitions are not established by the Retail R88h188 evidence. Playlist and timestamp for arbitrary inactive observations, native membership of a suspended queue, the observable `EnterQueue` effect (opaque helper, r88h310 answer:62,69), and server response timing are also UNKNOWN. Queue entry through `EnterQueue` as membership, matchmaking, and server settlement are out of scope.
