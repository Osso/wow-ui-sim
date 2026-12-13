# api-gaps-90 — Retail documented API gaps lane 90

Base: `origin/master` `1e8e4b63835d7b002ccc5b704d41bcd598eada2a`.
Branch: `lane/api-gaps-90`. Worktree: `/home/osso/.worktrees/wow-ui-sim-api-gaps-90`.

## Implemented APIs (4)

| API | Consumer (runtime-selected, reached) | Label |
|---|---|---|
| `C_AddOnProfiler.MeasureCall` | `Blizzard_SharedXML/BenchmarkUtil.lua:43` (`BenchmarkUtil.RunBenchmark`); file unconditional at `Blizzard_SharedXML.toc:27` | VERIFIED return shape from `AddOnProfilerDocumentation.lua:131-148,181-193` |
| `C_AddOnProfiler.AddMeasuredCallEvent` | recorded inside measured calls; doc `AddOnProfilerDocumentation.lua:11-21` | VERIFIED doc text ("adds a measured event to any ongoing measured calls; does nothing if none") |
| `GetCurrentGraphicsSetting` | `Blizzard_FrameXML/Bindings_Standard.xml:1419` (`TOGGLEGRAPHICSSETTINGS` body 1417-1428) | VERIFIED consumer lines |
| `SetCurrentGraphicsSetting` | `Bindings_Standard.xml:1421,1424` | VERIFIED consumer lines; 0/1 domain INFERRED |

## Consumer selection proof

- Profiler: `BenchmarkUtil.lua` is listed unconditionally in
  `Blizzard_SharedXML.toc:27`. The test asserts the original
  `BenchmarkUtil.RunBenchmark` and `ScriptBenchmarkMixin` load from
  Blizzard_SharedXML, drives `RunBenchmark(bench, 2, "x", "y")`, and
  asserts `RunIteration` ran twice with forwarded `self`/args, one
  results row per iteration, and `OnIterationFinish` receiving each
  row. No feature predicate can short-circuit past `MeasureCall`:
  both iterations store results and callback rows.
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

### C_AddOnProfiler.MeasureCall / AddMeasuredCallEvent

- `MeasureCall(func, ...)` runs `func(...)` inside a measured frame
  and returns `(results, returns...)`. `results` carries
  `elapsedMilliseconds`, `elapsedTicks`, `allocatedBytes`,
  `deallocatedBytes`, `events` per `AddOnProfilerCallResults`.
- `AddMeasuredCallEvent(name)` appends `{name, elapsedMilliseconds,
  elapsedTicks, allocatedBytes, deallocatedBytes}` to the innermost
  frame; outside any frame it does nothing and cannot leak into a
  later call (test-proven).
- Wrapped errors propagate unchanged; the frame is popped on error so
  no stale events survive (test-proven).
- Accepted shape limitations (documented in code):
  - `elapsedTicks` reports 0 — VERIFIED limitation: documented as
    `BigInteger` (doc `:177,186`) but the simulator has no native
    profiling tick clock feeding profiler results;
    `GetTicksPerSecond` is the existing simulator nanosecond
    policy constant, not a results clock. Disclosed here and in
    code; no tick producer is invented.
  - Byte fields delta against rilua's current-heap estimate
    (`gc_total_alloc`); rilua has no cumulative deallocation
    counter, so `deallocatedBytes` honestly reports 0. Per-event
    byte fields are cumulative-from-frame-start snapshots,
    matching the documented snapshot wording (doc `:174-175`);
    enclosing results use totals. Fields are always present and
    numeric.
- State: `SimState::profiler_measured_calls` stack, unconditional
  (registration runs under every profile).

### GetCurrentGraphicsSetting / SetCurrentGraphicsSetting

- Real stored state: `SimState::current_graphics_setting: i32`,
  default 0, Retail-only (the registrar lives in the
  `client-retail`-only `video_capabilities::graphics` module).
- Domain INFERRED: only 0 (normal) and 1 (raid) are accepted; other
  writes error without mutation. Both values are exercised by the
  original binding consumer.
- Publication: both rows carry VERIFIED R88y flag 3
  (`secure_publication_data.rs`), so registration routes through
  `native_registration_destinations` — global plus a separate
  secure-environment closure (unpaired install), matching flag-3
  semantics. No duplicate registrations.

## Allowlist / sweep updates

- `tests/data/api_surface/retail-missing.txt`: removed exactly
  `C_AddOnProfiler.AddMeasuredCallEvent`, `C_AddOnProfiler.MeasureCall`,
  `GetCurrentGraphicsSetting`, `SetCurrentGraphicsSetting` (all
  `# not-yet`). `AutoChooseCurrentGraphicsSetting` was not selected
  and its row remains.
- `tests/data/api_surface/wowforever-missing.txt`: removed the 2
  profiler rows (registration is unconditional; the profiler is
  present under Forever too). Forever has no graphics-setting rows
  and the graphics pair stays Retail-only.
- `tests/data/patch_6_0_2_sweep_known_gaps.json`: removed
  `diff-wt-global-api-GetCurrentGraphicsSetting-277` and
  `diff-wt-global-api-SetCurrentGraphicsSetting-366`;
  `diff-wt-global-api-AutoChooseCurrentGraphicsSetting-11` remains.
- `tests/data/patch_11_1_7_sweep_known_gaps.json`: removed
  `wt-global-api-C_AddOnProfiler.AddMeasuredCallEvent-27` and
  `wt-global-api-C_AddOnProfiler.MeasureCall-29`.
- No generated data edited; removals only. Sort order preserved
  (allowlist reader asserts sorted/unique; audit passes).

## Tests

`tests/api_gaps_90.rs` (Retail, `optional-tests`):

- `measure_call_drives_original_benchmark_consumer` — drives the
  original `BenchmarkUtil.RunBenchmark`; rejects constant/no-op
  producers by requiring per-iteration rows, forwarded returns,
  ordered recorded events, error propagation, and no leak from
  outside-frame events.
- `graphics_setting_round_trips_and_rejects_out_of_domain` —
  falsification 1: replacing the setter with a no-op must leave the
  stored value untouched. Falsification 2: values round-trip 1 then
  0 (a constant getter fails). 2 and -1 rejected without mutation.
- `toggle_graphics_binding_uses_original_consumer` — real keypress
  through the original binding body in both directions, plus the
  `RAIDsettingsEnabled=0` non-touch falsification.

RED (clean base `1e8e4b6383`, slot-1 build, isolated cvars): all
three failed on the missing APIs themselves (`MeasureCall must be
registered`, etc.). Logs: `handoff/api-gaps-90/red/*.log`.

GREEN (slot-1 `optional-tests` build with implementation): each
lane test `1 passed; 0 failed` (logs
`handoff/api-gaps-90/green/*.log`). Retail API audit
(`api_surface_audit::documented_api_surface_matches_allowlist`,
prefork) `1 passed; 0 failed; 1 total`; publication sweeps
`patch_6_0_2`, `patch_11_1_7`, `patch_12_0_0` each
`1 passed; 0 failed; 1 total` (run bound to the worktree mount;
the audit reads `data/secure-publication/*.csv` via the
compile-time manifest path). Stock check: `wow-sim --no-addons
--no-saved-vars lua-errors` printed `[]` (exit 0), isolated cvars.
Zero build warnings in the Retail receipt; `cargo fmt --check`
clean; original cvars SHA256 unchanged before/after every probe
(`38127b9ebadb7d64a82ea17a43be197328d5a075bd9be7b3a0694bf4c4ffdc10`).

Readability (`rust-code-analysis-cli`, changed files): no function
exceeds cognitive 15 / cyclomatic 20 (`measure_call` 1/5,
`build_call_results` 2/2, `add_measured_call_event` 2/3,
`register_current_graphics_setting_member` 2/7). No new
vocabulary findings; `build_call_results` SLOC 58 is table
emission, extracted as its own named function.

## Cross-profile

- Forever (`client-wowforever`, `optional-tests` integration,
  slot-1, 0 warnings):
  `api_surface_audit::forever_documented_api_surface_matches_allowlist`
  `1 passed; 0 failed` with the 2 profiler rows removed. Graphics
  pair is Retail-only (no Forever rows existed).
- PTR (`client-ptr`): lib + integration built with 0 warnings; the
  prefork target carries its pre-existing
  `requires client-retail or client-mists` compile guard, so no PTR
  prefork audit run exists. Profiler present; graphics pair not
  registered (`graphics.rs` is `client-retail`-only).
- Mists and Wrath `cargo check --lib --tests` (slot-1): both
  `Finished` with 0 warnings / 0 errors. Profiler methods compile
  under all profiles (state field unconditional); graphics code is
  Retail-gated out.

## Source lines

- `src/c_api/c_addon_profiler.rs:28-29` method-table entries;
  `MeasuredCallFrame` `:451-466`; `gc_byte_counters` `:469-475`;
  `measure_call` `:477-507`; `profiler_now_ms` `:509-514`;
  `build_call_results` `:516-573`; `add_measured_call_event`
  `:575-590`.
- `src/c_api/video_capabilities/graphics.rs:92` registrar call;
  `register_current_graphics_setting` `:99-110`; member registrar
  `:112-131`; getter `:133-137`; setter `:139-148`.
- `src/lua_api/state/sim_state.rs:123` `current_graphics_setting`
  (Retail-gated); `:127` `profiler_measured_calls` (unconditional).
  `src/lua_api/state.rs:182-183` initialization (0 / empty).

## Exclusions honored

No avoided namespace touched. No master-loot / `UnitHasRelicSlot` /
`UnitBattlePetSpeciesID`. Nothing from `docs/specs/api-gaps-89.md`
rejected list. No Blizzard/vendor Lua patched; no fallback or
constant default producer (byte/tick fields are measured deltas
against real simulator counters, zero only where the underlying
counter honestly reports zero, with the limitation documented in
code).
