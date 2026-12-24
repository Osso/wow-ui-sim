# Forever supplied rank, PvP timer and effective level

Scope: Forever 1.60.1.70707, simulator Admin inputs. R88h255 verifies the stock readers, not native mutation sequences.

- INFERRED: changing `A_Admin.SetSpellBookItemLowRank(spellID, lowRank)` emits `SPELLS_CHANGED` after recording the predicate. The original open Spellbook rebuilds its list, respecting Show All Spell Ranks. Equal writes do not emit this simulator notification.
- INFERRED: changing `A_Admin.SetPVPTimer(running, deadlineMs)` emits `PVP_TIMER_UPDATE("player")` after storing the supplied fields; the original portrait arms or clears the countdown. This does not change flag or desired PvP state. Equal writes do not emit this simulator notification. The stock text ticks locally; at the deadline the simulated server clears the PvP flag and the timer flag ([contract](classic-player-commands.md)).
- INFERRED scenario contract: `UnitEffectiveLevel("player")` projects the supplied nonzero effective level independently of `UnitLevel`. Zero means unscaled, so the actual level is used. A changed supplied field emits `UNIT_LEVEL("player")` after storage. Native effective-only transitions and native applicability are UNKNOWN, not a demonstrated native UI defect.
- VERIFIED stock behavior: Guild Perks refreshes its cached row name, icon and spell ID on show. `GuildPerks.lua:31–39,59–66` has no live event refresh. Native live replacement is UNKNOWN; no producer or vendor change is justified for it.

## Forever source evidence

- `Blizzard_APIDocumentationGenerated/SpellBookDocumentation.lua:651,968`; `Blizzard_PlayerSpells/SpellBook/Blizzard_SpellBookFrame.lua:98–107,136–148,172–174,554–591`.
- `Blizzard_APIDocumentationGenerated/UnitDocumentation.lua:1124,4024,4353`; `Blizzard_UnitFrame/Mainline/PlayerFrame.lua:189–196,232–240`; `Blizzard_UIPanels_Game/Camelot/PaperDollFrame.lua:425–428,492–513`.
- `Blizzard_Communities/GuildPerks.lua:4–9,31–47,59–66`.
