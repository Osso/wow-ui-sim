# Native CVar defaults for Retail and Forever

Evidence: clean-room 2026-12-20 item 11, native registrations in Retail 12.1.5.70688 and Forever 1.60.1.70707. The simulator applies Retail evidence to its 12.1.5 profile. Other profiles and earlier Retail epochs retain their existing defaults.

## What it must do

| CVar | Retail 12.1.5 | Forever 1.60.1 |
|---|---|---|
| `GamePadCameraPitchSpeed` | `"1"` | `"1.000000"` |
| `GamePadCameraYawSpeed` | `"1"` | `"1.300000"` |
| `userFontScale` | `"1.000000"` | `"1.000000"` |
| `userFontScaleGlue` | `"1.390000"` | `"1.390000"` |
| `KioskLobbyKickSeconds` | `"30"` | `"30.000000"` |

- [ ] `GetCVarDefault`, `C_CVar.GetCVarDefault`, and the default field of `C_CVar.GetCVarInfo` return the profile string. Existing metadata flags and persisted overrides stay unchanged.
- [ ] On Forever glue, a temporary scale changes the current value without changing the default. Removing it restores the prior current value.

The Retail pitch, yaw, and kiosk entries are native string literals and retain that text. The other entries were registered as binary32 values. The displayed decimal strings round-trip to the confirmed binary32 values. The native float-to-string rule is unknown; the simulator keeps the existing fixture representation only for values that agree with the registrations.

## Implementation and tests

- `src/cvars.rs`: profile defaults loaded before per-environment overrides. `GamePadCameraPitchSpeed`, `GamePadCameraYawSpeed`, and `KioskLobbyKickSeconds` already have the verified Retail literals. Forever's kiosk default already matches its verified value.
- `tests/wowless_generated_cvars.rs::profile_cvar_defaults_match_confirmed_registrations` checks the default readers. `tests/forever_glue_text_scale.rs` checks the original Blizzard glue `TextSizeManager` at the registered and temporary scales and verifies that the override does not change the default.
- [Runtime registration](cvar-registration.md) describes `RegisterCVar`, which does not replace an existing default.
