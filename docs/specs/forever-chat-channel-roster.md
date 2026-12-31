# Forever chat channel roster

VERIFIED: Camelot 70707 `ChatInfoDocumentation.lua:66–82` declares `GetChannelRosterInfo(channelIndex, rosterIndex)`; selected `Blizzard_Channels/Mainline/ChannelRoster.lua:202–220` initializes the selected text channel's visible row from these results.

INFERRED: Resolve the supplied channel index and one-based row from the existing joined-channel model. Return local player followed by invited members in stable name order, with the stored owner/moderator flags. Return nothing for missing rows. Return the existing player GUID for self; remote GUIDs are unknown and therefore nil, not invented. Native ordering, membership acceptance and presence are unknown.

VERIFIED (both Classic captures, stock `Blizzard_Channels`): Mists, Era and Anniversary have `C_ChatInfo.GetChannelRosterInfo` and the `C_PlayerInfo` queries of a player location (`GetClass`, `GetName`, `GetRace`, `GetSex`, `IsConnected`). `tests/classic_request_windows.rs` shows the members in the stock channel window and makes one the owner.
