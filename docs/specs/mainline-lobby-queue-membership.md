# Mainline lobby queue membership

- VERIFIED: Retail `LobbyMatchmakerInfoDocumentation.lua:61–68` declares `IsInQueue()` as a boolean. The mainline PVP UI TOC selects `Mainline/Blizzard_PVPUI.lua:2417–2433`, which displays Join or Leave according to the query. Forever excludes Camelot from the PVP UI TOC.
- INFERRED: `A_Admin.SetMainlineLobbyQueued(bool)` supplies the current membership snapshot on Retail, independently of mainline entry capability and event realm queue flags. The initial empty scenario is not queued.
- VERIFIED (declarations): Retail `LobbyMatchmakerInfoDocumentation.lua:11,25,34,52,70,125–128` declares abandonment, playlist, state, start time, response, and queue states.
- INFERRED: `A_Admin.SetMainlineLobbyQueueDetails(playlist, state, startTime)` supplies a queue snapshot; `IsInQueue` is true for non-None states. Original queue and proposal panels read the snapshot. `AbandonQueue` clears it and emits `LOBBY_MATCHMAKER_QUEUE_ABANDONED` when previously active. `RespondToQueuePop` records the choice for a proposed queue until host settlement, readable through `A_Admin.GetMainlineLobbyQueueResponse()`.
- UNKNOWN: inactive playlist and timestamp defaults, native response and transition timing. This model does not simulate matchmaking or server settlement.
