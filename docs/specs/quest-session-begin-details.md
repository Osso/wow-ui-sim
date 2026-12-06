# Quest Session begin details

- VERIFIED: Retail and Forever `QuestSessionDocumentation.lua` declare `GetSessionBeginDetails()` with nullable `QuestSessionPlayerDetails` containing name and GUID. `Blizzard_FrameXML.toc` selects `QuestSession.lua` (Retail line 136; Forever line 145). Its start dialog at lines 472–488 enables responses for another initiator and disables them for the local player.
- INFERRED: `A_Admin.SetQuestSessionBeginDetails(name, guid)` supplies the invitation initiator on Retail and Forever. Passing nil for name removes the snapshot. An explicit transition to phase `none` clears it. The getter returns a fresh table or nil.
- UNKNOWN: native invitation creation and end timing, and whether additional restrictions apply to receiving invitations.

## Begin response

- VERIFIED declaration: Retail, Forever, PTR `QuestSessionDocumentation.lua:109` accepts a required boolean and returns no values.
- INFERRED: record the response for the supplied begin details. Replacing those details clears the prior response. `A_Admin.GetQuestSessionBeginResponse()` exposes the response; remote lifecycle changes remain host supplied.
- Original Retail consumer: `QuestSession.lua:469`; test `retail_namespace_consumers::original_quest_session_begin_response`.
- UNKNOWN: response eligibility, remote settlement and events.
