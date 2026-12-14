# Sound handle queries

VERIFIED (Retail, PTR and Forever `SoundDocumentation.lua`): `C_Sound.GetSoundScaledVolume` and `C_Sound.IsPlaying` take a numeric handle and return one number and one boolean respectively. The declarations specify `AllowedWhenUntainted`.

## What it must do

- [ ] VERIFIED (Retail clean-room answer relayed to this lane): an unknown numeric handle returns `0` / `false` without error. INFERRED: PTR and Forever use the same miss policy.
- [ ] VERIFIED (relayed answer): a missing or nonnumeric argument raises. INFERRED: use the simulator's shared untainted-argument diagnostic for denied secret handles. Plain handles still work for tainted callers.
- [ ] INFERRED: headless `PlaySoundWithOptions` returns `true, handle` with independent playback per call only when playback is established for a simulator-supported kit (`SUPPORTED_SOUND_KITS`, the `build_soundkit_map` keys). An unsupported kit returns no values, matching the base MayReturnNothing result. A new handle has `volumeOverride` or unit volume. Zero volume is not a stop. `StopSound` removes only the selected handle; queries then report a miss.
- [ ] INFERRED: device playback uses the live sink volume until stop or completion. A device play failure returns no values and does not create headless playback.
- [ ] VERIFIED (base source): Mists, Wrath, Era and Anniversary retain their existing Lua answers `1` / `false`.

## Implementation inventory

- `src/c_api/c_sound/options.rs` — options playback and queries.
- `src/lua_api/globals/missing_surface.rs` — `StopSound`.
- `src/sound/real.rs` — live volume.

## Tests asserting this spec

- `tests/keep_models_89.rs` — playback, stop, argument and publication boundaries.
- `tests/patch_12_1_0_struct_shapes.rs` — recorded options and headless return count.

## Known gaps

- UNKNOWN: native volume scaling and completed-handle lifetime. No elapsed-time expiry is claimed for headless playback.
- UNKNOWN: native mute and unmute returns. VERIFIED (base source): both still return one `true`; restart returns nothing. These globals are outside the handle model.
