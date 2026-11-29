# Voice control settings

**INFERRED:** The original settings UI and voice toggle on Retail and Forever consume the same simulator voice settings and local mute/deafen state. No actual voice transport is modeled.

## Contract

- `GetInputVolume` and `SetInputVolume` project the existing normalized microphone volume to the 0–100 slider range. A setting update also writes the corresponding CVar.
- `GetVADSensitivity` and `SetVADSensitivity` read and write the sensitivity CVar in the documented slider range. The original display inverts the sensitivity value.
- `GetCommunicationMode` and `SetCommunicationMode` read and write the mode CVar using the published enum. A change queues its documented event.
- `SetInputDevice` and `SetOutputDevice` select a known device in the supplied catalog, update its CVar and queue the active-device event when changed. An unknown ID does not change the catalog.
- `SetMuted`, `SetDeafened`, `ToggleMuted` and `ToggleDeafened` update the existing mute and deafen flags; a change queues the respective boolean event. The flags are independent.

The selected original `Blizzard_SettingsDefinitions_Shared/Audio.lua` registers the input/output device settings, input volume, sensitivity and communication mode (Retail lines 240, 309, 327, 343–346, 383). `Blizzard_VoiceToggleButton/VoiceToggleButton.lua:33–50,101–125` reads and toggles flags. The two models do not claim native service behavior, invalid-device semantics or timing parity.

## Pinned declarations

`Blizzard_APIDocumentationGenerated/VoiceChatDocumentation.lua`:

| API | Retail 70688 | Forever 70707 |
|---|---:|---:|
| GetCommunicationMode | 186 | 195 |
| GetInputVolume | 204 | 213 |
| GetVADSensitivity | 399 | 408 |
| SetCommunicationMode | 668 | 709 |
| SetDeafened | 678 | 719 |
| SetInputDevice | 688 | 729 |
| SetInputVolume | 698 | 739 |
| SetMuted | 741 | 782 |
| SetOutputDevice | 751 | 792 |
| SetVADSensitivity | 793 | 834 |
| ToggleDeafened | 842 | 883 |
| ToggleMuted | 856 | 897 |

Tests: `voice_audio_devices::original_voice_settings_round_trip` and `voice_login_consumer::original_voice_mute_controls_toggle_model` load the original Game-screen consumers and exercise two distinct settings values or both flag states.
