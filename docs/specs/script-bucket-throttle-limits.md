# Script balances and their limits

Answer 192 gives the balance mechanism for Retail 12.1.5.70688 and Mists 5.5.4.70631 (VERIFIED). PTR, Forever, Era and Anniversary are INFERRED. Wrath 3.3.5a has no such mechanism in our evidence: the simulator registers no CVar and never debits there.

`GetScriptBucketThrottleLimits()` is a Rust global for the `retail-12-1-5` epoch that publishes a fresh table read from the modeled CVar storage each call (keep-models-86); the earlier zero-valued PTR mock is retired. Identity of CVar values with the returned fields is UNKNOWN (keepmodels86 answer:10-12 shows the native getter reads stored int64 tick globals and converts ticks*1000/frequency with int32 truncation; defaults 800/500/20000/1000 are UNKNOWN in the searched trees). The simulator applies no int cast and reads modeled CVar storage; a bare `SetCVar` is therefore visible on the next call here, whereas natively it is INFERRED visible only after setter/apply rewrites ticks (answer:12).

## What it must do

- [x] Publish the getter only for the PTR API epoch; preserve earlier-retail absence.
- [x] Return exactly one fresh table with exactly four numeric fields read from the `luaScriptBucketThrottle*` CVars (registered defaults 800/500/20000/1000; native tick defaults UNKNOWN, keepmodels86 answer:11):
  - `luaScriptBucketThrottleMaxMsPerSecondNormal`
  - `luaScriptBucketThrottleMaxMsPerSecondRestricted`
  - `luaScriptBucketThrottleMaxMsBurstNormal`
  - `luaScriptBucketThrottleMaxMsBurstRestricted`
- [x] Keep returned tables independent: modifying a result cannot affect another result or a later call.

## How it works

- [Lua API](../lua-api.md)
- [Client profiles](client-profiles.md)

## Implementation inventory

- `src/lua_api/globals/real/script_bucket_limits.rs`: Rust producer; fresh table from CVar storage each call (no int cast; tick globals unmodeled), gated by `retail-12-1-5`.
- `src/cvars.rs`: the five CVar defaults on every profile but Wrath.
- `src/lua_api/script_balance.rs`: the call boundaries, the balance selection, the CVar settings and the refusal.
- rilua `vm/state/script_balance.rs`: the two balances, refill, admission and debit.

## Tests asserting this spec

- `src/lua_api/script_balance_tests.rs`: debit start, refusal and continued dispatch, refusal text, disabled debit, settings, timer callbacks and reload, on a hand-driven script clock.
- `src/loader/tests/wow_api_globals/patch_12_1_5_script_throttle_mock.rs`: exact keys, registered values, arity, independent results, and profile behavior before/after bootstrap.
- `tests/keep_models_86.rs`: defaults, CVar mutation visibility, independence, Rust-producer check.
- `src/cvars.rs` tests: registered defaults by profile.

## Balances

- [ ] Two balances are shared by all addons: normal (maximum and initial 20000 ms, 800 ms per second) and restricted (1000 ms, 500 ms). The state that selects the watchdog limit selects the balance: long limit = normal.
- [ ] Refill counts whole elapsed seconds; the fraction is lost.
- [ ] An insecure script does not start while the selected balance is zero. A running script is never stopped. `luaScriptBucketThrottleEnabled` does not change this test.
- [ ] The outermost measured call is charged once, on its return, when its source is then insecure. The complete interval leaves the balance that is selected at that return, to a minimum of zero.
- [ ] The debit is off until the first `PLAYER_ENTERING_WORLD` dispatch of a UI has returned, also after `ReloadUI`; `luaScriptBucketThrottleEnabled` zero also stops it. `ReloadUI` sets both balances to the maximum.
- [ ] The four numeric CVars set the maximum and the refill. A zero value is ignored. A lower maximum clamps the balance; the clamp applies at the next script call.
- [ ] A refused call is lost. The error handler receives one argument: `ERROR_SCRIPT_EXECUTION_LIMIT`, else `Script from "%s" has exceeded its execution time limit.`, with the insecure source. Dispatch continues with the next handler.
- [ ] Measured calls: frame script handlers, timer callbacks, registered event callbacks, key binding bodies and addon files.

## Known gaps

- The VM refusal (`insecure scripts exceeded execution limit for addon %s`) at the first insecure closure activation inside a secure call is not modeled.
- A secure function that becomes tainted while it runs is not charged.
- The native client has a second readiness condition for the debit (an initialization-completion callback). The simulator uses only the `PLAYER_ENTERING_WORLD` condition.
- Macro text and native calls that no list entry above covers are not measured. Whether the client measures them is UNKNOWN.
- `hardcoreScriptThrottlingEnabled` is registered; its effect is UNKNOWN and it changes nothing.
