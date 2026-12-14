# Sound handle queries

## Contract

- `C_Sound.GetSoundScaledVolume(soundHandle)` returns one non-nilable number: the volume override recorded for that playing handle, or `0` when no override was recorded. `C_Sound.IsPlaying(soundHandle)` returns one non-nilable boolean: whether the handle is currently playing. Both declarations are `AllowedWhenUntainted` (Retail, PTR and Forever `SoundDocumentation.lua`); a tainted secret handle argument raises instead of publishing a value. An untainted caller may pass a wrapped handle and reads the same modeled values.
- Playback through `C_Sound.PlaySoundWithOptions` records its `volumeOverride` (default `1` when absent) against the returned handle and marks the handle playing. `StopSound(handle)` clears the handle: afterwards `IsPlaying` is false and the scaled volume reads `0`.
- VERIFIED (clean-room census, Retail; INFERRED same on Forever): a valid numeric unknown handle returns `0` / `false` with no error. A missing or non-numeric argument raises (VERIFIED). The representation of a finished handle is UNKNOWN; here a stopped handle reads volume `0` and not playing.
- `MuteSoundFile(fileID)` / `UnmuteSoundFile(fileID)` maintain a muted-file set keyed by numeric fileDataID. Legacy globals in both builds (VERIFIED); they take one argument, a fileDataID number or a path string (VERIFIED), so a string argument is accepted without inventing a numeric ID. Return values are UNKNOWN; base arity is kept: each returns `true`. Parsing and invalid-input errors are INFERRED (non-number/non-string raises). `Sound_GameSystem_RestartSoundSystem()` returns no values (base Lua contract, INFERRED).
- The legacy driver catalog (`Sound_GameSystem_GetNumOutputDrivers` and siblings) stays in `globals::real::sound_drivers` with its supplied-device model; this lane does not change it.

## Publication

- Retail, PTR, Forever: Rust producers (`src/c_api/c_sound.rs` for the `C_Sound` queries, `src/lua_api/globals/real/sound_drivers.rs` for the legacy globals).
- Mists, Wrath, Era, Anniversary: base Lua defaults unchanged (volume `1`, never playing, mute/unmute `true`).
- The temporary Lua defaults for these five functions are deleted; the remaining driver-catalog and combat-audio defaults in `sound_driver_defaults.rs` follow the same cfg split.

## Tests asserting this spec

- `tests/keep_models_89.rs`: `sound_volume_override_round_trips_and_unknown_handle_is_zero`, `sound_is_playing_tracks_play_and_stop`, `sound_mute_set_round_trips_distinct_files`, `sound_queries_reject_secret_handles_from_tainted_execution`, `sound_queries_keep_base_lua_defaults_on_classic_profiles`.
- `tests/legacy_sound_driver_catalog.rs` — supplied driver catalog through the original audio options consumer (unchanged).

## Open questions

- Representation of a finished handle (UNKNOWN).
- Native return values of `MuteSoundFile`/`UnmuteSoundFile` (UNKNOWN; base `true` kept).
- Whether a handle's scaled volume survives `StopSound` natively (UNKNOWN; here it clears with the handle).
