# Secure call errors

- [x] VERIFIED (W22, Retail 70688 and Forever 70707): `securecallfunction(fn, ...)` and `securecall(fn, ...)` catch callback errors synchronously. Successful results pass through without a status boolean. Preserve nil positions and the registered primitives' taint and name-lookup behavior.
- [x] INFERRED: use the simulator's script error reporter and configured error handler. A failed handler does not unwind the caller. Do not synthesize an event.
- [ ] UNKNOWN: exact failure return count, configured handler participation, and native error events. No failure result is modeled.

`tests/securecall_rust_names.rs` checks named and direct calls, failure recovery and multiple results. The upstream callback in `asynctests.lua:299` must reach its timer registration after calling `securecallfunction(error, marker, 0)`.
