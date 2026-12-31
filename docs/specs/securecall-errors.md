# Secure call errors

- [x] VERIFIED (W22, Retail 70688 and Forever 70707): `securecallfunction(fn, ...)` and `securecall(fn, ...)` catch callback errors synchronously. Successful results pass through without a status boolean. Preserve nil positions and the registered primitives' taint and name-lookup behavior.
- [ ] The error handler runs before the unwind, so `debugstack` in the handler sees the failing function; the caller continues; the failed call returns no values. VERIFIED for Retail, Forever and Mists (clean-room request 97 Q2; the Forever zero-value link is INFERRED). INFERRED for PTR, Wrath, Era and Anniversary; Wrath's vendor UI has `securecall` and no `securecallfunction` user.
- [ ] A successful call returns all its results, also none.
- [ ] `securecallmethod` uses the same invocation; its method lookup ignores the metatable.
- [ ] `securecallmethod` raises the standard Lua type error when argument 1 is no table or argument 2 no string (a number neither). VERIFIED for Retail, PTR, Forever and Mists (answer 425 B2), the wording for Retail only.
- [ ] Taint: `securecall` clears the caller taint (simulator policy). `securecallfunction` keeps it on Retail, PTR and Forever, and clears it on the other clients. `securecallmethod` keeps it on every client, and the tag of the method replaces it (VERIFIED on Retail, PTR, Forever and Mists, answer 593). Each of them restores the source of the caller after the call.
- [ ] The error handler starts with the source at the raise, not with that of the caller. INFERRED on Retail, PTR, Forever and Mists (answer 593).
- [ ] A handler that fails does not unwind the caller. No event is synthesized.
- [ ] "script ran too long" inside a secure call is handled like any error: reported, and the caller continues. INFERRED from source: the deadline stays expired, so the VM raises it again within 10,001 dispatch steps, outside the secure call unless the next one catches it.

Not modelled: Retail queues the error instead when there is no handler or the handler is re-entered. UNKNOWN: native error events.

`tests/securecall_errors.rs` checks the failure contract. `tests/securecall_rust_names.rs` checks named and direct calls, failure recovery and multiple results. The upstream callback in `asynctests.lua:299` must reach its timer registration after calling `securecallfunction(error, marker, 0)`.
