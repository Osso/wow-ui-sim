# GC pacing

Per-tick garbage collection for the OnUpdate path. The collector is stopped
during each tick and stepped once at the end of the tick; the step budget
scales with the allocation incurred in that tick. How it works lives in
[`docs/rilua-gc-scan-reduction.md`](../rilua-gc-scan-reduction.md).

## What it must do

- [x] Under sustained per-tick garbage allocation with no forced collection
  during the ticks, the heap growth across the second 120-tick window stays
  strictly below 4,096 KiB after a warmup window of 120 ticks
  (`tests/gc_pacing.rs`).
- [x] If a tick fails after the collector is stopped (for example, an
  invalid `__onUpdateMode` value), the collector is restarted before the
  error is returned, so automatic collection resumes on later allocations
  (`tests/gc_pacing.rs`).

## How it works

- [rilua-gc-scan-reduction.md](../rilua-gc-scan-reduction.md)

## Implementation inventory

- `src/lua_api/on_update.rs` — `fire_state` tick path and the
  allocation-scaled end-of-tick budget.

## Tests asserting this spec

- `tests/gc_pacing.rs`

## Known gaps (current cycle)

- The 4,096 KiB bound covers only the tested workload; it is not a
  general heap guarantee (adversarial stepmul/finalizer workloads can
  still outpace the per-tick step).
- Tick latency: the pacing cost per tick has no current measurement; do
  not claim one from historical startup measurements.

## Out of scope

- Changing rilua's collector, cycle costs, or `collectgarbage` stepmul
  semantics.
- Raising heap limits or forcing full collections on a schedule.
- Non-tick allocation pacing (bootstrap deferred GC is Track -1 and
  unchanged).
