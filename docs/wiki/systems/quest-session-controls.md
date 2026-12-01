# Quest Session controls

`QuestSession` stores the host's control phase and pending command. It does not derive eligibility from party size or leadership. The original quest log uses the available and pending commands for presentation.

## Content

**VERIFIED (Retail 70783):** `Blizzard_FrameXML/Blizzard_FrameXML.toc:137` selects `QuestSession.xml` for Mainline. `QuestSession.lua:1057–1074,1092–1094` gives dialogs and pending commands priority. `Blizzard_UIPanels_Game/Blizzard_UIPanels_Game_Mainline.toc:76` selects `Mainline/QuestMapFrame.xml`; its session control uses `QuestMapFrame.lua:634–695` to show Start or active status.

**INFERRED (R88h144, 70688 local decisions):** the host supplies one of five control phases and a separate pending command. Start and Stop eligibility are unavailable while a command is pending. The snapshot setter does not emit session events; the host supplies the observed event separately. Which native transitions result in created, joined, left or destroyed is **UNKNOWN**.

## Sources

- [Control contract](../../specs/quest-session-controls.md) — input and query requirements.
- `Blizzard_APIDocumentationGenerated/QuestSessionDocumentation.lua:10–100,132–192` and `QuestSessionConstantsDocumentation.lua:13–16` — pinned Retail declarations and enum.

## See Also

- [[consumer-selection-and-red-proof]] — selected original UI and rejection of constant producers.
