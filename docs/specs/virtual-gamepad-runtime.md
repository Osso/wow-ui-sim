# Virtual gamepad runtime

Retail and WoW Forever publish controller selection, configuration, LED and vibration APIs over a virtual controller, not physical hardware. VERIFIED declarations in the pinned `Blizzard_APIDocumentationGenerated/GamePadDocumentation.lua`:

| API | Forever line | Retail line |
|---|---:|---:|
| ApplyConfigs | 28 | 28 |
| ClearLedColor | 93 | 93 |
| DeleteConfig | 97 | 97 |
| GetActiveDeviceID | 108 | 108 |
| GetConfig | 153 | 144 |
| GetLedColor | 198 | 189 |
| SetConfig | 241 | 222 |
| SetLedColor | 252 | 233 |
| SetVibration | 262 | 243 |
| StopVibration | 288 | 269 |
| GetDeviceMappedState (Retail prerequisite) | 168 | 159 |

VERIFIED: Forever `Blizzard_SharedXML/Blizzard_SharedXML.toc:67` selects `Shared/InputIcons/InputDeviceIconSetManager.lua`, whose `GetActiveGamepadDeviceIconSet` uses the active ID and mapped-state label at lines 34–42. The other methods have no direct call in the pinned Forever or Retail Lua cache outside API declarations.

## What it must do

- [ ] INFERRED: a supplied virtual controller supplies the active ID and mapped identity; a mismatched ID has no mapped state. Without a supplied controller, the active ID is zero (native sentinel UNKNOWN).
- [ ] INFERRED: configuration records preserve the documented optional ID components and nested mapping fields. `SetConfig` replaces the record for an exact ID, `GetConfig` returns an independent copy or nil, and `DeleteConfig` removes that ID from both the record store and ID enumeration.
- [ ] INFERRED: configuration writes are staged; `ApplyConfigs` publishes the matching label for the supplied device and fires the documented synchronous `GAME_PAD_CONFIGS_CHANGED` event. A specific vendor/product match takes priority over a less specific ID. Native merge rules and event frequency are UNKNOWN.
- [ ] INFERRED: the LED starts with the supplied device color; a set overrides it and clear restores the supplied default. `GetLedColor` returns a new `ColorMixin` with RGB channels. The absence of a virtual controller represents no LED output (black); native absent-device color is UNKNOWN.
- [ ] INFERRED: each vibration type tracks its supplied intensity in [0, 1], zero clears that type, and stop clears all types. Native type vocabulary, mixing and range rules are UNKNOWN.

## How it works

- [Virtual gamepad runtime](../wiki/systems/virtual-gamepad-runtime.md)

## Implementation inventory

- `src/c_api/scenario_observations/gamepad_runtime.rs`: virtual device and configuration/output state, Lua boundary.
- `src/c_api/scenario_observations/gamepad_runtime/config.rs`: documented configuration records and argument decoding.
- `src/c_api/scenario_observations/gamepad_configuration.rs`: configuration ID enumeration.
- `src/c_api/c_game_pad.rs`: integration with the existing Forever mapped-state projection.
- `crates/sim-system/src/c_api/c_game_pad_retail.rs`: Retail mapped identity with empty input sample arrays.

## Tests asserting this spec

- `tests/gamepad_buttons.rs::virtual_gamepad_configuration_and_outputs` (shared documented contract).
- `tests/gamepad_mapped_state.rs::original_icon_set_manager_selects_two_virtual_controllers` (Forever original consumer).

## Known gaps (current cycle)

- [ ] UNKNOWN: native device selection and physical mapping, merge/order behavior, LED defaults and vibration types.

## Out of scope

Physical device polling, SDL mapping installation, operating-system output, persistence, and native transformation of raw controller input. The existing host-supplied stick snapshot remains independent; `ApplyConfigs` updates mapped identity, not the host's physical input samples.
