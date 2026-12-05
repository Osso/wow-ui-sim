# Mainline lobby queue membership

- VERIFIED: Retail `LobbyMatchmakerInfoDocumentation.lua:61–68` declares `IsInQueue()` as a boolean. The mainline PVP UI TOC selects `Mainline/Blizzard_PVPUI.lua:2417–2433`, which displays Join or Leave according to the query. Forever excludes Camelot from the PVP UI TOC.
- INFERRED: `A_Admin.SetMainlineLobbyQueued(bool)` supplies the current membership snapshot on Retail, independently of mainline entry capability and event realm queue flags. The initial empty scenario is not queued.
- UNKNOWN: native queue transitions and timing; the setter supplies observations, not a queue request implementation.
