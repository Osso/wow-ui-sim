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

The Retail pitch, yaw, and kiosk entries are native string literals and retain that text. VERIFIED (clean-room item 11): the other entries were registered as binary32 values with those numeric defaults. The displayed decimal strings round-trip to the confirmed binary32 values.

INFERRED: the six-decimal text for float-registered defaults follows the general float CVar convention in `data/patch-api/sources/12.1.0-api-changes.wikitext:1322` (`nameplateNotSelectedAlpha default=-1.000000`), which is also confirmed for Retail `userFontScaleGlue` at `:1333` (`userFontScaleGlue default=1.390000`). That basis applies the same convention to Retail `userFontScale` (`"1.000000"`) and to the Forever float texts. Round-to-nearest binary32 round-trip alone does not select six decimals because `"1.39"` and `"1.3"` also round-trip to the registered values. The exact native float-to-string conversion is UNKNOWN. `data/patch-api/sources/11.2.0-api-changes.wikitext:232` lists Retail `userFontScale default=1`, which is consistent only if that epoch registered a string; this change stays within the 12.1.5 epoch.

## Classic world map

- [ ] `worldMapOpacity` is `"0"`, so the windowed map opens opaque. VERIFIED for Mists, Era and Anniversary: `default: '0'` in the wowless captures `wow_classic`, `wow_classic_era` and `wow_anniversary` (`data/products/*/cvars.yaml`, `74352f0`). INFERRED for Wrath: its `WorldMapFrame_SetOpacity` uses the same scale. Test: `tests/mists_world_map_opacity.rs`.

## Implementation and tests

- `src/cvars.rs`: profile defaults loaded before per-environment overrides. `GamePadCameraPitchSpeed`, `GamePadCameraYawSpeed`, and `KioskLobbyKickSeconds` already have the verified Retail literals. Forever's kiosk default already matches its verified value.
- `tests/wowless_generated_cvars.rs::profile_cvar_defaults_match_confirmed_registrations` checks the default readers and labels the six-decimal text INFERRED. `tests/forever_glue_text_scale.rs` checks the original Blizzard glue `TextSizeManager` at the registered and temporary scales and verifies that the override does not change the default.
- [Runtime registration](cvar-registration.md) describes `RegisterCVar`, which does not replace an existing default.
