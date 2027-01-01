# Forever voice session controls

INFERRED: Forever voice settings, channel commands and channel discovery use supplied local voice-service state. Actual remote voice transport is not simulated.

## What it must do

- [ ] Mists, Era and Anniversary publish the same session, channel, member, device, volume, mute and push-to-talk calls, on the same model. VERIFIED: their `VoiceChatDocumentation.lua` has the arguments and results of Retail; only `GetJoinClubVoiceChannelError` is absent. INFERRED: the same service answers, because no capture shows a difference.
- [x] Push-to-talk binding reads and writes the selected chord through the original `CustomBindingManager`; an empty binding clears it.
- [x] `/voicechat party` and `/voicechat instance` activate the corresponding supplied joined channels. The original leave command deactivates the current channel.
- [x] A disabled login does not queue a channel command; an enabled pending login queues it until the supplied successful login event.
- [ ] The original mute button displays independent public silence and parental mute restrictions.
- [ ] Party selection restores the supplied party provider or preferred provider, while instance selection switches to Legacy.
- [x] The original microphone-test button starts and stops local capture and restores the former active channel, including when testing from two different channels.
- [x] The original channel-discovery method consumes a supplied pending-discovery flag once, leaving it false.

## Pinned declarations and consumers

VERIFIED: Forever 1.60.1.70707 `Blizzard_APIDocumentationGenerated/VoiceChatDocumentation.lua` contains the following declarations. The listed consumers are from the pinned UI, not copied implementations. `Blizzard_FrameXML.toc` selects `CustomBindingManager.lua`; `Blizzard_ChatFrameBase.toc` selects `Shared/SlashCommands.lua`; `Blizzard_Channels.toc` selects `[Family]/ChannelFrame.xml`, which loads `Mainline/ChannelFrame.lua`; `Blizzard_SettingsDefinitions_Shared.toc` selects `Audio.xml`, which loads `Audio.lua`.

| C_VoiceChat member | Declaration line | Original consumer |
| --- | ---: | --- |
| GetPushToTalkBinding | 381 | Blizzard_FrameXML/CustomBindingManager.lua:153, 119–130 |
| SetPushToTalkBinding | 824 | Blizzard_FrameXML/CustomBindingManager.lua:153, 131–139 |
| ActivateChannel | 11 | Blizzard_SettingsDefinitions_Shared/Audio.lua:34 |
| DeactivateChannel | 74 | Blizzard_ChatFrameBase/Shared/SlashCommands.lua:1583 |
| RequestJoinChannelByChannelType | 672 | Blizzard_Channels/Mainline/ChannelFrame.lua:510, 522 |
| Login | 632 | Blizzard_Channels/Mainline/ChannelFrame.lua:574 |
| BeginLocalCapture | 31 | Blizzard_SettingsDefinitions_Shared/Audio.lua:44 |
| EndLocalCapture | 94 | Blizzard_SettingsDefinitions_Shared/Audio.lua:51 |
| ShouldDiscoverChannels | 844 | Blizzard_Channels/Mainline/ChannelFrame.lua:778 |
| MarkChannelsDiscovered | 656 | Blizzard_Channels/Mainline/ChannelFrame.lua:786 |
| RestoreActiveVoiceProvider | 683 | Blizzard_Channels/Mainline/ChannelFrame.lua:516 |
| SetActiveVoiceProvider | 693 | Blizzard_Channels/Mainline/ChannelFrame.lua:509, 532 |
| IsSilenced | 568 | Blizzard_VoiceToggleButton/VoiceToggleButton.lua:77 |
| IsParentalMuted | 544 | Blizzard_VoiceToggleButton/VoiceToggleButton.lua:78 |

VERIFIED: VoiceChatStatusCode enum values for OperationPending, ClientAlreadyLoggedIn and Disabled are 1, 6 and 18 in the same generated file (lines 1448, 1453, 1465). Synchronous events and payloads are declared at lines 936–969.

INFERRED: key chords use the hyphen-separated default CVar; the native key encoding and empty result are not established. Local capture suspends active channel selection; ending capture allows the UI to restore it. A known joined channel can be activated locally, while an unknown channel type records a pending join. Native login and discovery completion must be supplied independently of these commands.

## How it works

- [Voice output volume](voice-output-volume.md)
- [Voice connection state](voice-connection-state.md)
- [Voice audio devices](voice-audio-devices.md)

## Implementation inventory

- `src/c_api/c_voice_chat_settings/forever.rs`: channel, login, capture, binding and discovery commands and queries.
- `crates/sim-base/src/lua_api/sim_substates/mod.rs`: voice session state.
- `crates/sim-social/src/lua_api/globals/missing_surface/voice_chat.rs`: projection of channel records used by the original channel UI.
- `crates/sim-social/src/c_api/c_voice_chat_login.rs`: supplied login and settings readiness observations.

## Tests asserting this spec

- `tests/voice_audio_devices.rs`: original binding manager, slash command and login queue, microphone test and discovery selectors.

## Known gaps (current cycle)

- [ ] UNKNOWN: native asynchronous join timing, capture failure paths, chord escaping and discovery trigger lifecycle.

## Out of scope

- Remote voice authentication, devices, audio transport and service discovery.
- Community membership changes and voice-member moderation.

INFERRED prerequisite: the undeclared Forever `IsChatChannelRaid` global is needed by the selected `Mainline/VoiceChatPrompt.lua:36`; it reads the existing home-group raid model for private and Discord party channels. This is not counted as a documented gap closure.

VERIFIED: Forever `ChatConstantsDocumentation.lua:52–54` declares the three Discord channel types (5–7). The original `Blizzard_ChatFrame/Mainline/FloatingChatFrameVoiceChat.xml:29` creates the mute control; the selected `Blizzard_VoiceToggleButton` addon supplies its behavior.
