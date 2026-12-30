# Voice member identity and controls

## Public contract

VERIFIED — pinned `Blizzard_APIDocumentationGenerated/VoiceChatDocumentation.lua` declares the following functions on Retail, Forever and PTR. The Forever and PTR declaration line numbers are identical.

| `C_VoiceChat` function | Retail line | Forever/PTR line | Arguments | Return |
|---|---:|---:|---|---|
| `GetLocalPlayerMemberID` | 237 | 246 | channel ID | nullable member ID |
| `GetMemberGUID` | 261 | 270 | member ID, channel ID | GUID |
| `GetMemberID` | 278 | 287 | channel ID, GUID | nullable member ID |
| `GetMemberInfo` | 295 | 304 | member ID, channel ID | nullable VoiceChatMember |
| `GetMemberName` | 312 | 321 | member ID, channel ID | nullable string |
| `GetMemberVolume` | 329 | 338 | PlayerLocation | nullable number |
| `IsMemberLocalPlayer` | 452 | 461 | member ID, channel ID | boolean |
| `IsMemberMuted` | 468 | 477 | PlayerLocation | nullable boolean |
| `IsMemberSilenced` | 500 | 509 | member ID, channel ID | nullable boolean |
| `SetMemberVolume` | 729 | 770 | PlayerLocation, number | none |
| `ToggleMemberMuted` | 846 | 887 | PlayerLocation | none |

`SetMemberMuted(playerLocation, muted)` and `IsMemberMutedForAll(memberID, channelID)` (nullable) are declared too; no stock Lua calls them. INFERRED: `SetMemberMuted` makes the change and sends the event of the toggle, and nothing when the state is already the asked one.

VERIFIED — Retail `Blizzard_Communities/CommunitiesMemberList.lua:1124-1138` selects the roster row and its active state. `Blizzard_Channels/RosterButton.lua:63-80` selects local player presentation; `VoiceActivityManager.lua:68-82,209-229` uses local member and GUID routing; `ChannelFrame.lua:602-615` announces names. `Blizzard_VoiceToggleButton/VoiceToggleButton.lua:252-270` reads and toggles mute and silence independently. `Blizzard_UnitPopup/UnitPopupCustomControls.lua:14-27,208-213` binds per-user volume via PlayerLocation; the slider range is 0–100 in `UnitPopupCustomControls.xml`.

INFERRED — The supplied voice-channel snapshot contains membership scoped to each channel, a GUID, a display name, local-player identity, activity, volume and independent mute/silence flags. The same GUID can participate in multiple channels with different member IDs. On a member volume or personal mute operation, update all memberships of that GUID and issue the documented change event for each changed membership. If the PlayerLocation cannot resolve to a supplied member, there is no mutation. Unknown IDs produce nil for nullable queries, false for the nonnullable local-player predicate, and an error for the nonnullable GUID query. Only volume values in the original slider's range are accepted.

INFERRED — Under chat messaging lockdown, fields of the member info table and sensitive scalar results are marked secret. This uses the native declaration annotations, not a claim about the exact native table representation. The supplied snapshot's `name` and `isMutedForMe` fields serve the original channel roster consumer in addition to the generated member structure.

UNKNOWN — Native handling of nonexistent GUID lookups, out-of-range volume, conflicting supplied member settings, exact event timing, and member table secrecy representation. This contract models local presentation and does not implement actual voice transport. The legacy `voice_chat.channels` settings/catalog model and supplied community-channel snapshot predate this contract; their consolidation is outside this change.
