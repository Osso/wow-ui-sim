# Rilua globals enumeration performance

Lane `rilua-next-perf` measured full-semantics `pairs(_G)` enumeration with `k:sub(1, #gk)` prefix probes (46,525 globals, 29 generated prefix keys). The workload uses only generic Lua APIs and the generic VM; there are no workload shortcuts, Lua semantic changes, or watchdog changes.

## Findings

- **VERIFIED (opt21, quiet batch, binary sha256 `5275ea296c78e4eb29a4e40dc715bf8ae3e48db00b3afe0df834ee65ddf209b4`):** single `measure_globals.lua` runs measured SCAN 177.44, 179.08, and 247.30 ms and total 195.40, 198.96, and 270.77 ms. A second 3-run batch ran while the host was loaded by other lanes: SCAN 300.89, 322.43, 389.31 ms; total 329.38, 353.65, 423.68 ms. The pinned globals-b baseline under its own conditions was 737/763/1106 ms.
- **VERIFIED:** generated enum prefixes have 29 entries and 14 distinct lengths. The hot split in the opt19 profile was `execute_inner` 30.83%, leaf `next` 16.39%, `intern_subslice` 15.65%, `fast_string_sub` 5.88%, and `try_plain_table_get` 5.77%.
- **VERIFIED (key count and attribution):** current `_G` has 46,525 keys versus 71,258 in the older globals-b baseline. A same-probe census comparison (`71,268` to `46,530`) shows the difference is mostly table names (`35,600` to `12,261`, `-23,339`) and strings (`26,987` to `25,587`, `-1,400`). Commit `e6747bb674`/`a64b87f3b3` (W23) stopped synthesizing anonymous XML object names, explaining the table delta. Commit `886bd2b8ad` (W20) masks Retail GlobalStrings by Game/Glue Flags, explaining the old-only strings without the Game bit; all 24,680 Game names are present in the keys dump. The earlier attribution to W20 alone was wrong.
- **VERIFIED (code scope):** optimization results came from generic changes: table-versioned raw `next` cursor cache on `LuaState` (no per-call app-data downcast), direct leaf result slots, fixed-layout `Val`, inline stack slots, string-method cache, aligned direct-mapped short-string cache, inline short strings, and leaf `string.sub`/iterator paths in the simulator.
- **VERIFIED (rilua-next-perf-b intact tainted challenge, final HEAD `f9156752`):** five real `WowlessChallenge` tainted `globals` callback runs at `WOW_SIM_LOG_HANDLER_TIMINGS=0` all ended `script ran too long` (191.3–196.1 ms deltas; scans progressed to 30k or 40k keys before the 200 ms budget). Earlier opt10 (`29bcf356`) and opt9 (`6994f6b8`) builds on the same code path returned a table in 3/5 and 2/5 runs at 148–189 ms; the remaining runs timed out. Under host contention the callback still watchdogs; a quiet run is not a guarantee.
- **VERIFIED (review defect fixes):** closure taint cache entries validate the live stamp, short-string and substring cache entries are invalidated when their string is removed, and guarded tests cover both paths plus re-interning after free.
- **VERIFIED (rilua-next-perf-c rework, rilua `2b0ce0f098`):** leaf dispatch reloads the live Rust function pointer and leaf flag, rejects stamped callees on both call and generic-for iterator paths, and re-enters dispatch after a leaf call so argument-side environment changes are visible. `StringTable::retain` invalidates each rejected short-cache entry. New tests reproduce all four counterexamples; randomized fast-versus-hooked-slow differential proptests cover taint stamps, environment reads, string identity, and host-function mutation. Rilua suite: 804 lib, 500 integration, 277 oracle, 14 unwind, 5 fuzz, 4 differential, 3 doc tests passed. Retail and Forever `wowless_globals` pass; stock `lua-errors` is `[]` on both; Mists and Wrath checks have 0 warnings.
- **VERIFIED (rilua-next-perf-c globals measurement, Retail binary `b96938d8`):** two 5-run `measure_globals.lua` batches on fresh child XDG copies measured SCAN 166.20–322.01 ms and totals 181.13–361.78 ms. Batch medians: 256.45/278.12 ms (host load not recorded); 293.08/322.62 ms with recorded host 52–57% of 32 and capacity `HOLD`. All 10-run medians: SCAN 282.14 ms, total 311.52 ms, versus the historical 763 ms median baseline.

## Sources

- [Globals workload test](../../../tests/wowless_globals.rs) — full enumeration contract and markers.
- [Compat next/string overrides](../../../src/lua_api/globals/compat_overrides.rs) and [fast string.sub](../../../src/lua_api/globals/real/fast_string_sub.rs) — generic simulator hot paths.
- Untracked handoff `~/.local/state/wow-ui-sim/handoff/rilua-next-perf/REPORT.md` — manifests, test counts, warning checks, and conditions.

## See Also

- [[rilua-mlua-gap-audit]] — rilua API and compatibility boundaries.
