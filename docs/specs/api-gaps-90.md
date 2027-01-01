# api-gaps-90 — Retail documented API gaps lane 90

Base: `origin/master` `1e8e4b63835d7b002ccc5b704d41bcd598eada2a`.
Branch: `lane/api-gaps-90`. Worktree (90b): `/home/osso/.worktrees/wow-ui-sim-api-gaps-90b`.

## Implemented APIs (2)

| API | Consumer (runtime-selected, reached) | Label |
|---|---|---|
| `GetCurrentGraphicsSetting` | `Blizzard_FrameXML/Bindings_Standard.xml:1419` (`TOGGLEGRAPHICSSETTINGS` body 1417-1428) | VERIFIED consumer lines |
| `SetCurrentGraphicsSetting` | `Bindings_Standard.xml:1421,1424` | VERIFIED consumer lines; 0/1 rejection INFERRED |

## Rejected APIs (2) — 90b review

| API | Consumer | Label |
|---|---|---|
| `C_AddOnProfiler.MeasureCall` | `Blizzard_SharedXML/BenchmarkUtil.lua:43`; unconditional at `Blizzard_SharedXML.toc:27` | REJECTED again (lane 90b) |
| `C_AddOnProfiler.AddMeasuredCallEvent` | recorded inside measured calls; doc `AddOnProfilerDocumentation.lua:11-21` | REJECTED again (lane 90b) |

Both profiler functions are rejected again. The lane-90 implementation
reported fabricated byte counts (`gc_byte_counters` returned
`(allocated, allocated)` from rilua's current heap, so
`deallocatedBytes` was always 0 and `allocatedBytes` was a heap-size
delta, not cumulative allocation) and `elapsedTicks` always 0.
`docs/specs/profiler-clock-frequency.md:36` forbids heap deltas and
zero counters. Nested events reached only the innermost frame
(`.last_mut()`), not all active calls as documented ("adds a measured
event to any ongoing measured calls").
Requirements to revisit: rilua cumulative allocation and free
counters, real elapsed ticks, and delivery to all active calls.
Until then both rows stay in the missing allowlists on every profile.
VERIFIED: `git diff 1e8e4b6383 -- src/c_api/c_addon_profiler.rs` is
empty in lane 90b (file byte-identical to base).

## Consumer selection proof

- Graphics: Retail loader selects `Bindings_Standard.xml`
  (`src/loader/addon.rs:1077,1156`, `load_profile_game_bindings`). The
  test binds `F12` to the original `TOGGLEGRAPHICSSETTINGS` action and
  presses the key through the simulator input path. With
  `RAIDsettingsEnabled=1` the original body flips 0→1 (raid notice)
  then 1→0 (normal notice); with the CVar off it must not touch the
  setting (falsification). Posted notice text uses sentinel globals
  because the panel fixture does not load generated strings; the
  branch taken is still the original body's.

## Behavior

### C_AddOnProfiler.MeasureCall / AddMeasuredCallEvent — rejected

No implementation. Registration, state (`profiler_measured_calls`),
and the lane-90 test were removed in lane 90b. See "Rejected APIs"
above for the fabrication findings and the rilua counters / real
ticks / all-active-calls delivery required to revisit.

### GetCurrentGraphicsSetting / SetCurrentGraphicsSetting

- Real stored state: `SimState::current_graphics_setting: i32`,
  default 0, on Retail, PTR and Forever (registrar:
  `video_capabilities::current_setting`). `tests/forever_pvp_and_guild_requests.rs`
  covers Forever.
- INFERRED: 0/1 rejection — only 0 (normal) and 1 (raid) are accepted;
  other writes are rejected (error) without mutation. The binding
  consumer only ever toggles 0 and 1; no VERIFIED evidence fixes the
  out-of-domain behavior. Both values are exercised by the original
  binding consumer.
- Publication: both rows carry VERIFIED R88y flag 3
  (`secure_publication_data.rs`), so registration routes through
  `native_registration_destinations` — global plus a separate
  secure-environment closure (unpaired install), matching flag-3
  semantics. No duplicate registrations.

## Allowlist / sweep updates

- `tests/data/api_surface/retail-missing.txt` (90b): restored
  `C_AddOnProfiler.AddMeasuredCallEvent` and
  `C_AddOnProfiler.MeasureCall` (`# not-yet`); removed only
  `GetCurrentGraphicsSetting`, `SetCurrentGraphicsSetting`.
  `AutoChooseCurrentGraphicsSetting` was not selected and its row remains.
- `tests/data/api_surface/wowforever-missing.txt` (90b): restored the
  2 profiler rows. Forever has no graphics-setting rows and the
  graphics pair stays Retail-only.
- `tests/data/patch_6_0_2_sweep_known_gaps.json`: removed
  `diff-wt-global-api-GetCurrentGraphicsSetting-277` and
  `diff-wt-global-api-SetCurrentGraphicsSetting-366`;
  `diff-wt-global-api-AutoChooseCurrentGraphicsSetting-11` remains.
- `tests/data/patch_11_1_7_sweep_known_gaps.json` (90b): restored
  `wt-global-api-C_AddOnProfiler.AddMeasuredCallEvent-27` and
  `wt-global-api-C_AddOnProfiler.MeasureCall-29` (file byte-identical
  to base).
- No generated data edited; removals only. Sort order preserved
  (allowlist reader asserts sorted/unique; audit passes).

## Tests

`tests/api_gaps_90.rs` (Retail, `optional-tests`):

- `measure_call_drives_original_benchmark_consumer` — REMOVED in 90b
  (profiler rejected; test file now graphics-only, unused
  `WowLuaEnv` import at former line 26 also removed).
- `graphics_setting_round_trips_and_rejects_out_of_domain` —
  falsification 1: replacing the setter with a no-op must leave the
  stored value untouched. Falsification 2: values round-trip 1 then
  0 (a constant getter fails). 2 and -1 rejected without mutation.
- `toggle_graphics_binding_uses_original_consumer` — real keypress
  through the original binding body in both directions, plus the
  `RAIDsettingsEnabled=0` non-touch falsification.

Lane-90 RED/GREEN logs (`handoff/api-gaps-90/`) are superseded by
90b reruns (`handoff/api-gaps-90b/`): graphics tests, Retail prefork
API audit, `patch_6_0_2` / `patch_11_1_7` / `patch_12_0_0` sweeps
(optional-tests), Forever API audit, stock Retail `lua-errors`
(`[]`), Mists/Wrath `cargo check --lib --tests` — each recorded
there with `1 passed; 0 failed` where applicable, 0 warnings,
rustfmt clean, and original cvars SHA256 unchanged.

Readability (`rust-code-analysis-cli`, changed files): no function
exceeds cognitive 15 / cyclomatic 20 (graphics registrar only in 90b; lane-90 profiler functions
removed). No new vocabulary findings in 90b.

## Cross-profile

- Forever (`client-wowforever`, `optional-tests` integration,
  slot-1, 0 warnings):
  `api_surface_audit::forever_documented_api_surface_matches_allowlist`
  `1 passed; 0 failed` with the 2 profiler rows restored (90b).
  Graphics pair is Retail-only (no Forever rows existed).
- PTR (`client-ptr`): lib + integration built with 0 warnings; the
  prefork target carries its pre-existing
  `requires client-retail or client-mists` compile guard, so no PTR
  prefork audit run exists. Profiler methods absent (rejected);
  graphics pair not registered (`current_setting.rs` is Retail and PTR only).
- Mists and Wrath `cargo check --lib --tests`: both `Finished` with
  0 warnings / 0 errors (90b rerun recorded in handoff). Graphics
  code is Retail-gated out; profiler file is base-identical.

## Source lines

- `src/c_api/c_addon_profiler.rs`: base-identical in 90b (no
  `MeasureCall`/`AddMeasuredCallEvent` entries).
- `src/c_api/video_capabilities/current_setting.rs`: registrar, member
  registrar, getter, setter for the graphics pair (INFERRED 0/1
  rejection, see registrar comment).
- `crates/sim-base/src/lua_api/state/sim_state.rs`: `current_graphics_setting`
  (Retail-gated). `src/lua_api/state.rs`: initialization (0).
  Lane-90 `profiler_measured_calls` state removed in 90b.

## Exclusions honored

No avoided namespace touched. No master-loot / `UnitHasRelicSlot` /
`UnitBattlePetSpeciesID`. Nothing from `docs/specs/api-gaps-89.md`
rejected list. No Blizzard/vendor Lua patched; no fallback or
constant default producer. Profiler pair rejected again in 90b
(see above) rather than shipped with fabricated counters.
