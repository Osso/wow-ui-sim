# GC pacing

Per-tick garbage collection for the OnUpdate path. The collector is stopped
during each tick and stepped once at the end of the tick; the step budget
scales with the allocation incurred in that tick. How it works lives in
[`docs/rilua-gc-scan-reduction.md`](../rilua-gc-scan-reduction.md).

## What it must do

- [x] Under sustained per-tick garbage allocation with no forced collection
  during the ticks, the heap does not grow in a second window of equal
  length after a warm-up window (`tests/gc_pacing.rs`).

## How it works

- [rilua-gc-scan-reduction.md](../rilua-gc-scan-reduction.md)

## Implementation inventory

- `src/lua_api/on_update.rs` — `fire_state` tick path and the
  allocation-scaled end-of-tick budget.

## Tests asserting this spec

- `tests/gc_pacing.rs`

## Known gaps (current cycle)

- Tick latency: the pacing cost per tick has no current measurement; do
  not claim one from historical startup measurements.

## Out of scope

- Changing rilua's collector, cycle costs, or `collectgarbage` stepmul
  semantics.
- Raising heap limits or forcing full collections on a schedule.
- Non-tick allocation pacing (bootstrap deferred GC is Track -1 and
  unchanged).
