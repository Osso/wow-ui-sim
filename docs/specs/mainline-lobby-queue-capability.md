# Mainline lobby queue capability

VERIFIED: Retail `LobbyMatchmakerInfoDocumentation.lua:43–50` declares `C_LobbyMatchmakerInfo.GetQueueFromMainlineEnabled()` as a boolean. `Blizzard_GroupFinder_Mainline.toc:10–11` selects `Mainline/PVEFrame.lua:508–524` and `Mainline/PVEFrame.xml:274`. The tutorial requires event-realm queues, the mainline-entry capability, and an eligible player.

VERIFIED: the Forever declaration is identical, but `Blizzard_GroupFinder.toc` excludes Camelot and `Blizzard_PVPUI.toc` also excludes Camelot. Those mainline tutorial consumers are not selected in Forever; retain the existing fallback there and in PTR.

INFERRED: `A_Admin.SetMainlineLobbyQueueEnabled(bool)` supplies the Retail queue-entry capability independently of event-realm queue flags. Unsupplied state retains the prior false default. The original tutorial, not the provider, applies the other visibility conditions.

UNKNOWN: native capability authority and event timing.
