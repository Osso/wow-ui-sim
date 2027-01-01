# Voice output volume

INFERRED: Forever voice output volume uses a normalized host volume and the original Audio settings percentage slider.

## What it must do

- [x] A setting change to either 27 or 83 reports the corresponding slider value via the original `PROXY_VOICE_OUTPUT_VOLUME` proxy.
- [x] A supplied voice settings readiness value permits the original five-second poll to initialize the setting.

VERIFIED declaration: Forever 1.60.1.70707 `Blizzard_APIDocumentationGenerated/VoiceChatDocumentation.lua:802` (`SetOutputVolume(number)`). `Blizzard_SettingsDefinitions_Shared/Blizzard_SettingsDefinitions_Shared.toc` selects `Audio.xml`; `Audio.lua:319–332` registers the output-volume proxy and slider.

## How it works

- [Voice audio devices](voice-audio-devices.md)

## Implementation inventory

- `crates/sim-social/src/c_api/c_voice_chat_settings.rs`: slider mutation.
- `crates/sim-social/src/c_api/c_voice_chat_login.rs`: host readiness observation.
- `crates/sim-social/src/lua_api/globals/missing_surface/voice_chat.rs`: existing output-volume read projection.

## Tests asserting this spec

- `tests/voice_audio_devices.rs`: `forever_original_voice_output_slider`.

## Known gaps (current cycle)

- [ ] UNKNOWN: native out-of-range behavior, event emission and rounding.

## Out of scope

- Remote voice transport.
