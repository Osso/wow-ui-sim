# GC pacing

Per-tick garbage collection for the OnUpdate path. The collector is stopped
during each tick and stepped once at the end of the tick; the step budget
scales with the allocation debt incurred in that tick. How it works lives in
[`docs/rilua-gc-scan-reduction.md`](../rilua-gc-scan-reduction.md).

## What it must do

- [x] The in-tick `gc_stop` stays: no allocation-driven auto stepping runs
  inside a tick (Track -1 perf gain preserved).
- [x] The end-of-tick step budget is proportional to the allocation debt
  incurred during the tick, scaled by rilua's step multiplier, with the
  prior 1024 work-unit step as a floor.
- [x] Under sustained per-tick garbage allocation with no forced collection,
  `collectgarbage("count")` stays bounded by the live set plus pacing slack;
  it does not grow linearly with tick count.

## How it works

- [rilua-gc-scan-reduction.md](../rilua-gc-scan-reduction.md)

## Implementation inventory

- `src/lua_api/on_update.rs` — `fire_state` tick path and the
  debt-proportional end-of-tick budget.

## Tests asserting this spec

- `tests/gc_pacing.rs`

## Known gaps (current cycle)

- None.

## Out of scope

- Changing rilua's collector, cycle costs, or `collectgarbage` stepmul
  semantics.
- Raising heap limits or forcing full collections on a schedule.
- Non-tick allocation pacing (bootstrap deferred GC is Track -1 and
  unchanged).
