# Native CVar defaults

Evidence: clean-room 2026-12-20 item 11, native registrations in Retail 12.1.5.70688 and Forever 1.60.1.70707. The simulator applies Retail evidence to its 12.1.5 profile. Earlier Retail epochs retain their existing defaults. Wrath does too, except [`worldMapOpacity`](#classic-world-map). Mists, Era and Anniversary: see [Classic clients](#classic-clients).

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

INFERRED: the six-decimal text for float-registered defaults follows the general float CVar convention in `data/third-party/warcraft-wiki/patch-api/sources/12.1.0-api-changes.wikitext:1322` (`nameplateNotSelectedAlpha default=-1.000000`), which is also confirmed for Retail `userFontScaleGlue` at `:1333` (`userFontScaleGlue default=1.390000`). That basis applies the same convention to Retail `userFontScale` (`"1.000000"`) and to the Forever float texts. Round-to-nearest binary32 round-trip alone does not select six decimals because `"1.39"` and `"1.3"` also round-trip to the registered values. The exact native float-to-string conversion is UNKNOWN. `data/third-party/warcraft-wiki/patch-api/sources/11.2.0-api-changes.wikitext:232` lists Retail `userFontScale default=1`, which is consistent only if that epoch registered a string; this change stays within the 12.1.5 epoch.

## Retail table

Source: wowless `10b4a6c1b19c`, product `wow`, build 12.1.5.70783: the last capture of `wow` before 12.1.7. `tools/gen_cvar_profiles.py` pins one revision for each profile and writes `crates/sim-data-profile/data/third-party/wowless/cvar_profile_retail.rs`.

- [ ] `C_CVar.GetCVarInfo` and the console list know only the CVars of 12.1.5. For a CVar that only newer clients have, `GetCVar` and `GetCVarDefault` return `nil`, and `GetCVarInfo` returns nothing.
- [ ] A value that the user stored for such a CVar is kept in the file. `GetCVar` returns it only after `RegisterCVar` ([registration](cvar-registration.md)).
- [ ] All clients: `heroTalentsCollapse` is not registered, so `SetCVar` and a stored value have no effect. Patch 11.1.5 removed it (`data/third-party/warcraft-wiki/patch-api/sources/11.1.5-api-changes.wikitext`), and no wowless capture has it (VERIFIED), but the stock hero talent frame still writes it. So the frame opens expanded in each session.
- [ ] The captured value applies to 17 defaults that had another simulator value: the four `accessibilityScreenNarration*` CVars, `discordClientEnabled`, `discordDisplayName`, `nameplateCheckDistanceForTarget`, `nameplateNotSelectedAlpha`, `nameplateShowAllPersonalAuras`, `nameplateShowFriendlyRealmName`, `raidFramesDispelIndicatorOverlayAnimation`, `worldMapShowCursorCoords`, `worldMapShowPlayerCoords`, `movieSubtitleBackground`, `housingLayout_Camera_MaxDistance`, `nameplateEnemyNpcAuraDisplay` and `nameplateEnemyPlayerAuraDisplay`. The Retail (12.1.5.70783), PTR (12.1.7.71238) and Forever (1.60.1.71427) captures agree on each value. The 12.1.0 page gives the same value for the first 13; for the last four the captures are the only evidence. Not run yet.
- [ ] PTR: `userFontScaleGlue` has the captured default `1.390000`, as Retail and Forever.
- [ ] A stored user value stays, also when it equals the old default: the file does not tell a choice from a copy of the default.
- Screen narration runs on the login and character screens only (`NarrationUtil.ShouldBeEnabled`). With the captured defaults the first login screen shows the stock question whether to keep it on. The simulator records the speech requests and plays no sound.
- [ ] `crates/sim-base/src/cvars.yaml` has precedence over the captured defaults. `volumeFogUse16BitTexture` is not in the YAML and has the captured default `"1"`; the 11.2.0 page documents `0`.

## Forever

Source: the wowless capture `wowf` 1.60.1.71427.

- [ ] Each captured default replaces the value of `crates/sim-base/src/cvars.yaml`, which holds Retail values. So enemy nameplates start hidden, whispers show inline, and the camera distance factor is `1.000000`.
- [ ] `showTutorials` and `lockActionBars` keep the simulator choice `"0"` (captured: `"1"`).
- [ ] `GamePadEnable` is `"1"` (VERIFIED, answer 648, 70707), so `C_GamePad.IsEnabled` is true. The interface stays the mouse and keyboard one: the stock files ask `C_InputInterfaceStyle.GetCurrentStyle` ([interface style](forever-input-interface-style.md)).
- [ ] Seven `encounterTimeline*` CVars have the defaults that 70707 registers (VERIFIED, answer 648). The capture of the later build 71427 has no default for them.
- [ ] The values with evidence from the native 69913 and 70707 builds (`FOREVER_PROFILE_CVARS`) win over the capture.

## Names of the client

- [x] On Retail, PTR and Forever a name is a built-in CVar only if the capture of the client has it. For another name `GetCVar` and `GetCVarDefault` return `nil` and a write stores nothing. A stored value stays in the file ([registration](cvar-registration.md)).
- [x] `NATIVE_CVARS_OUTSIDE_THE_CAPTURE` has the exceptions. VERIFIED: the script limits (R88bn), `legacyFriendSystemEnabledClient` and `socialUIEnabledClient` (R88h148), and `TTSUseCharacterSettings`, which the capture omits by name. VERIFIED on Retail and Forever (691): `ChromaEffectsEnable` and `ChromaEffectsFactionColor`, which each normal Windows start registers; INFERRED on PTR. `Aftermath`, `AftermathCallstacks`, `AftermathShaderDebug` and `enableMemoryTrap` of the patch pages have no value (INFERRED, 691: the names are not in the program).
- [x] `hideHelptips` is no CVar; the host has a setting for the tips ([help tips](help-tips.md)).
- [x] Test: `tests/wowless_generated_cvars.rs::names_of_other_clients_have_no_value`.

## Classic clients

Source: the wowless captures `wow_classic` 5.5.4.70268 (Mists) and `wow_classic_era` 1.15.9.70003 (Era and Anniversary), commit `3f355e4`: the builds of their UI files. `tools/gen_cvar_profiles.py` writes them to `crates/sim-data-profile/data/third-party/wowless/cvar_profile_{mists,era}.rs`. Wrath has no capture; see [Wrath CVar defaults](wrath-cvar-defaults.md).

- [ ] Each captured default replaces the value of `crates/sim-base/src/cvars.yaml`, which holds Retail values. A CVar that the YAML lacks gets its captured default.
- [ ] `showTutorials` and `lockActionBars` keep the simulator choice `"0"` of all clients (captured: `"1"`). `lastCharacterGuid` keeps its YAML value: the captured `(null)` is a login value (INFERRED).
- [ ] `C_CVar.GetCVarInfo` returns the captured account, character, locked, secure and readonly flags. It returns nothing for a CVar that is only in the simulator, and the console list omits such a CVar.
- KNOWN DIFFERENCE from the native client on Mists, Era, Anniversary and Wrath: `crates/sim-base/src/cvars.yaml` has names that their capture does not have (Mists 162, Era and Anniversary 168; most are Retail names). The simulator gives their value; the native client gives `nil`. `C_CVar.GetCVarInfo` and the console list omit them. Retail, PTR and Forever: [below](#names-of-the-client).
- The captures have lowercase names. A CVar that the YAML lacks appears in lowercase in the console list.
- The Anniversary profile runs the 1.15.9 UI, so it uses the Era capture. The capture `wow_anniversary` is from the 2.5.6 client and is not used.

## Classic world map

- [ ] `worldMapOpacity` is `"0"`, so the windowed map opens opaque. VERIFIED for Mists and Era: `default: '0'` in the wowless captures `wow_classic` and `wow_classic_era` (`data/products/*/cvars.yaml`, `74352f0`). INFERRED for Wrath: its `WorldMapFrame_SetOpacity` uses the same scale. Test: `tests/mists_world_map_opacity.rs`.

## Implementation and tests

- `crates/sim-base/src/cvars.rs`: profile defaults loaded before per-environment overrides. `GamePadCameraPitchSpeed`, `GamePadCameraYawSpeed`, and `KioskLobbyKickSeconds` already have the verified Retail literals. Forever's kiosk default already matches its verified value.
- `tests/wowless_generated_cvars.rs::profile_cvar_defaults_match_confirmed_registrations` checks the default readers and labels the six-decimal text INFERRED. `tests/forever_glue_text_scale.rs` checks the original Blizzard glue `TextSizeManager` at the registered and temporary scales and verifies that the override does not change the default.
- `tests/wowless_generated_cvars.rs::wowless_cvar_profile_metadata_and_listing`: the Retail table, the absent CVars and a stored value. `crates/sim-base/src/cvars.rs::test_persistence_roundtrip`: an unknown name survives a new session.
- `tests/classic_native_cvars.rs`: the Classic defaults, the simulator choices and the flags.
- [Runtime registration](cvar-registration.md) describes `RegisterCVar`, which does not replace an existing default.
