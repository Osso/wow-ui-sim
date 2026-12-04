# Forever visible UI audit 16 — chat, raid lock, guild bank and deletion

## Incoming chat (Retail and Forever)

- VERIFIED: `Blizzard_ChatFrameBase/Mainline/ChatFrameOverrides.lua:680` (Forever), `:668` (Retail), calls `C_ChatInfo.IsChatLineCensored(lineID)` before adding a message. `ChatInfoDocumentation.lua:348` declares the numeric argument and Boolean result in both profiles.
- VERIFIED (R88h165, Retail 70688): the default Say and Whisper group masks select General, not Combat Log or Voice. INFERRED: use the same existing mask table for Forever first-login and reset routing. UNKNOWN: the native Forever mask array.
- VERIFIED: the original `FloatingChatFrame.lua:2798–2812` suppresses General whispers in the `popout` setting. `Blizzard_SettingsDefinitions_Frame/Social.lua:178–186` supplies `inline` as a valid setting; the original-consumer test selects that mode rather than changing suppression behavior.
- INFERRED: ordinary supplied lines are not censored unless `A_Admin.SetChatLineCensored(lineID, true)` supplies that observation. A false observation clears the bit. The original formatter displays ordinary lines with sender formatting and leaves supplied censored text unformatted. UNKNOWN: native censorship policy, approval lifecycle, and line-ID reuse.

## Raid lock (Retail and Forever)

- VERIFIED: `PlayerScriptDocumentation.lua:1402` (Retail), `:1618` (Forever), declares `RespondInstanceLock(acceptLock)` with no return. `Blizzard_StaticPopup_Game/GameDialogDefs.lua:2365–2378` (Forever) sends true for Accept and false for Leave Instance.
- INFERRED: a response consumes the active unexpired offer, records its decision in the timer state and issues `INSTANCE_LOCK_STOP`. A new offer resets the local decision. UNKNOWN: native acknowledgement, permanent lockout and world-exit settlement.

## Guild bank (Retail and Forever)

- VERIFIED: `Blizzard_GuildBankUI/Mainline/Blizzard_GuildBankUI.lua:253–325` (Forever) tests guild balance, leadership and the stock `MAX_BUY_GUILDBANK_TABS` cap. `Blizzard_StaticPopup_Game/GameDialogDefs.lua:613–619` calls the legacy `BuyGuildBankTab()`; Retail secure publication contains the global. The same original bank consumer uses `SetGuildBankTabInfo(tab, text, iconTexture)` at `:890–904`. No pinned generated declaration was identified for these legacy calls.
- INFERRED: purchase is local settlement when the bank is open, the player is guild leader, a slot is available and guild funds cover the supplied quote. Debit only guild funds, add one viewable/depositable empty tab with the supplied rank stack limit and refresh tabs and balance. The UI's localized unnamed-tab presentation and question-mark icon are used. The supplied quote is unchanged until a new host quote arrives. UNKNOWN: server pricing progression, new-tab defaults and settlement/event order.
- INFERRED: rename saves the specified owned tab's name and icon when the open bank grants the existing edit permission, and refreshes the original title. UNKNOWN: native title validation and durable persistence.

## Owned item deletion (Forever)

- VERIFIED: `Blizzard_Game/Camelot/EventImplementation.lua:48–69` supplies the original gamepad deletion dialog; `Blizzard_StaticPopup_Game/GameDialogDefs.lua:1555–1581` calls `C_Item.DeleteItem(itemGUID)` rather than cursor deletion. `ItemDocumentation.lua:103` declares this API for Forever; there is no corresponding Retail declaration.
- INFERRED: resolve the GUID using the current bag ownership model, reject a missing or locked slot, remove only its stack and publish normal inventory changes. Preserve other stacks of the same item ID. The supplied confirmation event is the test boundary; physical controller gestures, native GUID lifetime and server deletion acknowledgement are UNKNOWN.
