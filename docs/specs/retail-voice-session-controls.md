# Retail voice session controls

Extend the [Forever local session model](forever-voice-session-controls.md) to the matching Retail declarations. Native service transport is not modeled.

## What it must do

- [ ] INFERRED: `GetPushToTalkBinding` and `SetPushToTalkBinding` round-trip the ordered key array through `CustomBindingManager`; an empty binding clears it.
- [ ] INFERRED: `RequestJoinChannelByChannelType` activates a supplied channel by type when requested. `DeactivateChannel` clears the selected channel without removing its record. The original slash command receives both activation and deactivation events.
- [ ] INFERRED: `LeaveChannel` deactivates the active channel, removes its record and sends `VOICE_CHAT_CHANNEL_REMOVED`; an unknown channel changes nothing.
- [ ] `RequestJoinAndActivateCommunityStreamChannel` makes the join pending (`IsChannelJoinPending`); no voice server answers it.
- [ ] INFERRED: `ActivateChannelTranscription` and `DeactivateChannelTranscription` change the supplied channel at once and send `VOICE_CHAT_CHANNEL_TRANSCRIBING_CHANGED` for a real change.
- [ ] `GetLocalPlayerActiveChannelMemberInfo` gives the player's row of the active supplied channel, nil without one.
- [ ] `GetPTTButtonPressedState` (nil) and `IsSpeakForMeAllowed` read supplied inputs; the supply sends the documented events. VERIFIED (clean-room answer 508): the locale decides the second one, so it is true for enUS. The accessibility settings page reads it.
- [ ] VERIFIED (clean-room answer 508): `CreateChannel` without a voice login sends `VOICE_CHAT_ERROR(0, 18)`, forgets the pending joins and returns 18; Forever also ends the audio capture. INFERRED: with a login it returns OperationPending and waits for the server.
- [ ] VERIFIED (clean-room answer 508): `SetPortraitTexture` leaves the texture for an unknown member. INFERRED: a known member has the portrait of its unit.
- [ ] INFERRED: `Login` returns Disabled for disabled service, OperationPending for a new enabled connection, and ClientAlreadyLoggedIn for a logged-in session. Completion requires the supplied host login observation.
- [ ] INFERRED: `ShouldDiscoverChannels` reads the supplied pending flag; `MarkChannelsDiscovered` clears it after the original ChannelFrame processes categories.
- [ ] INFERRED: `IsSilenced` and `IsParentalMuted` read independent supplied flags and select the original mute button atlas.

## Evidence

VERIFIED declarations in Retail `Blizzard_APIDocumentationGenerated/VoiceChatDocumentation.lua`:

| API | Line | Retail original consumer |
|---|---:|---|
| GetPushToTalkBinding | 372 | Blizzard_FrameXML/CustomBindingManager.lua:129 |
| SetPushToTalkBinding | 783 | same |
| DeactivateChannel | 74 | Blizzard_ChatFrameBase/Shared/SlashCommands.lua:1532 |
| RequestJoinChannelByChannelType | 657 | Blizzard_Channels/ChannelFrame.lua:269 |
| Login | 623 | Blizzard_Channels/ChannelFrame.lua:307 |
| ShouldDiscoverChannels | 803 | Blizzard_Channels/ChannelFrame.lua:464 |
| MarkChannelsDiscovered | 641 | Blizzard_Channels/ChannelFrame.lua:472 |
| IsSilenced | 559 | Blizzard_VoiceToggleButton/VoiceToggleButton.lua:77 |
| IsParentalMuted | 535 | Blizzard_VoiceToggleButton/VoiceToggleButton.lua:78 |

The status codes are declared at VoiceChatDocumentation.lua:1374–1392. The original channel activation announcement also calls `IsChatChannelRaid` in Blizzard_Channels/VoiceUtils.lua:13, represented by the generated secure-publication row rather than API documentation; the home group model already implements it for Forever. `ChatConstantsDocumentation.lua:48–50` declares Retail's channel types. No independent instance raid roster is modeled.

## Implementation inventory

- `src/c_api/c_voice_chat_settings/forever.rs`: shared local session and host inputs.
- `crates/sim-social/src/c_api/c_voice_chat_settings.rs`: profile registration.
- `crates/sim-social/src/c_api/c_voice_chat_login.rs`: host login completion.
- `crates/sim-social/src/lua_api/globals/missing_surface/voice_chat.rs`: existing channel record projection.
- `src/lua_api/globals/group_queries.rs`: prerequisite chat-channel raid observation.

## Tests asserting this spec

`tests/voice_audio_devices.rs`: Retail original binding manager, slash channel selection and leave, login queue, channel discovery, and mute icon selectors.

## Known gaps

- [ ] UNKNOWN: native status/error precedence, pending join progression and channel discovery scheduling, empty key representation, mute policy and event timing.

## Out of scope

Remote voice transport and independent instance group rosters.
