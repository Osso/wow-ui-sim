# Mainline lobby queue membership

- VERIFIED: Retail `LobbyMatchmakerInfoDocumentation.lua:61–68` declares `IsInQueue()` as a boolean. The mainline PVP UI TOC selects `Mainline/Blizzard_PVPUI.lua:2417–2433`, which displays Join or Leave according to the query. Forever excludes Camelot from the PVP UI TOC.
- INFERRED: `A_Admin.SetMainlineLobbyQueued(bool)` supplies the current membership snapshot on Retail, independently of mainline entry capability and event realm queue flags. The initial empty scenario is not queued.
- VERIFIED (declarations): Retail `LobbyMatchmakerInfoDocumentation.lua:11,25,34,52,70,125–128` declares abandonment, playlist, state, start time, response, and queue states.
- INFERRED: `A_Admin.SetMainlineLobbyQueueDetails(playlist, state, startTime, active)` supplies independent queue observations. Original queue and proposal panels read the snapshot. The response is readable through `A_Admin.GetMainlineLobbyQueueResponse()`.
- VERIFIED (R88h188, Retail 70688): On enabled abandon, active and state clear, playlist and start time remain, and the local abandoned event fires. Declining a pop clears active, state and start time and emits the event before recording the response. Accepting does not clear these stores.
- UNKNOWN: playlist and timestamp for arbitrary inactive observations, active flag of suspended queues, and server response timing. This model does not simulate matchmaking or server settlement.
