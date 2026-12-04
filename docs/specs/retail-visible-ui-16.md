# Retail visible UI audit 16

## Contracts

- Guild rank assignment updates the supplied roster member identified by GUID, not a different member. The original menu can promote or demote an eligible member. VERIFIED declaration: Retail `GuildInfoDocumentation.lua:312`. INFERRED local authority and roster refresh; remote delivery UNKNOWN.
- Edit Mode deletion removes a custom layout and closes the confirmation. If the active layout is deleted, select preset 1; if a preceding layout is deleted, shift the active index. Preserve other layout records. The index policy is INFERRED. VERIFIED declarations: Retail `EditModeManagerDocumentation.lua:91`, Forever `:100`.
- Chat roster rows follow the selected display channel; use the shared display-row model, including its distinct joined numbers, nil selection miss, and supplied count semantics. INFERRED member order and missing invited-member GUIDs. VERIFIED declaration: Retail `ChatInfoDocumentation.lua:66`.
- Combat Log filter names accept ordinary nonempty single-line labels without markup (INFERRED). The selected original Add Filter dialog inserts distinct named filters. VERIFIED declaration: Retail and Forever `ChatInfoDocumentation.lua:436`.
- Channel reorder and Chat Defaults reuse the existing Forever policy in [forever-chat-settings-reset-reorder](forever-chat-settings-reset-reorder.md). VERIFIED declarations: Retail `ChatInfoDocumentation.lua:512,579`; original `Blizzard_ChatFrameBase/Mainline/FloatingChatFrame.lua:1670–1710` calls `ResetChatWindows(fontSize)`. Native-only reset persistence UNKNOWN.
- Reset Chat Positions redocks shown windows while retaining the names, contents and stored geometry (INFERRED order: window ID). VERIFIED original `Blizzard_StaticPopup_Game/GameDialogDefs.lua:350–355` calls `RedockChatWindows()`. Retail publication table 70688 also lists `ResetChatColors`, `ResetChatWindows` and `RedockChatWindows`; signatures and exact native defaults UNKNOWN.
