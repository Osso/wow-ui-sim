# Duration core

Clock-driven duration state for the existing Lua table proxy in `src/lua_api/globals/lua_duration_object.rs`. Stored timing, the rate and the getter formulas follow [clean-room answer 222](#rate-and-endpoint-formulas). Its other formulas and the bounded secret-duration policy below are simulator choices, not confirmed native WoW semantics.

## What it must do

- [x] Preserve table-proxy identity, hidden metatable, method names, and current profile publication; instances hold independent timing state.
- [x] Configure start, duration and rate with `SetTimeFromStart`; configure end, duration and rate with `SetTimeFromEnd`; configure a rate 1 interval with `SetTimeSpan`. No value is scaled when stored.
- [x] Query endpoints, total, elapsed, remaining, rate, and zero/activity status consistently while a bound manual clock advances or rewinds.
- [x] Use simulator elapsed time (the `GetTime` time source) for an unbound clock and `C_DurationUtil.GetCurrentTime`.
- [x] Reset timing/rate without changing the selected clock; `SetToDefaults` also clears that clock binding.
- [x] Reject tested nonfinite endpoints/durations, negative durations, reversed spans, and negative rates before changing timing state. A negative rate is simulator policy, native UNKNOWN. A rate of 0 is stored. Additional overflow/nonfinite-rate rejection is implemented but not separately proven.

- [x] Return elapsed/remaining fractions from the same timing state, with clock-boundary clamping, rewind, and modifier validation. Focused proof passed 7/7 on retail 12.0.0 (reused matching hashes), 12.0.5, and 12.0.7; see `/tmp/verify-duration-percent-ledger.json`.

### Copy and assignment

- [x] `Copy` returns one independent duration with the source's configured endpoint (start or end), duration, and rate; later timing changes on either object do not affect the other.
- [x] `Assign(other)` transfers configured timing into the existing receiver and returns no values; self-assignment leaves state unchanged.
- [x] Copy the optional clock reference, not the clock object. Clock advancement is shared; rebinding either duration is independent. An unbound source clears the receiver's previous clock binding.
- [x] Preserve receiver identity and custom fields during assignment. Reject missing or non-duration sources before changing receiver state.

Cached `LuaDurationObjectAPIDocumentation.lua` describes copying a duration and assigning another duration into the receiver. Clock-reference handling, custom-field retention, and validation above are simulator policies, not native historical-client evidence. Only modeled timing and clock state transfer; arbitrary source fields are not part of duration state.

### Bounded secret timing — explicit simulator guesses

Forever's cached `LuaDurationObjectAPIDocumentation.lua` declares the three timing setters as `SecretArguments = "AllowedWhenUntainted"`, describes `HasSecretValues` as non-secret metadata, and explicitly says `SetToDefaults` clears secret state. Native `Blizzard_AuraButton.lua:167–169` passes `secretwrap(...)` into timing setters. `/tmp/ellesmere-forever/duration-secret-input-red.stderr` reproduces all three setters rejecting those wrappers while the caller is untainted. User-run Forever probes are unavailable.

The following choices are **informed simulator guesses**, not native-verified lifecycle or output semantics:

- [x] Timing setters accept authenticated rilua wrappers through `unwrap_secret`; arbitrary userdata still fails numeric validation. A wrapped nil optional rate means the ordinary default rate of one. All arguments validate before timing changes.
- [x] Any wrapped timing argument makes all three stored timing slots secret. Slots `-1`, `-2`, and `-3` contain VM-owned wrappers, never plaintext plus a public flag (slot `-4` is a plain boolean: the object holds its end, not its start); `rawget` therefore does not disclose their numeric payloads. `HasSecretValues` derives its non-secret boolean from these wrappers.
- [x] Secret configuration persists through ordinary timing reconfiguration, `Reset`, and assignment from a plain source. Only `SetToDefaults` clears it through the duration-method surface. Reset retains the selected clock; defaults clears it.
- [x] `Copy` can copy opaque wrapped slot values and the clock reference without unwrapping, including from a tainted caller. `Assign` requires an untainted caller when either source or destination contains secret timing, and retains existing destination secrecy.
- [ ] Timing getters, `IsZero` and the activity predicates of an object with secret timing give an add-on secret results, and a secure caller plain ones. Blizzard's notes to 12.0.0 say that the methods "return secret results back to Lua". `Evaluate*` and `Format*` do the same; of a color from a color curve the channels are secret (INFERRED). `GetClock`, `Copy` and `HasSecretValues` are never secret.
- [ ] `StatusBar:SetTimerDuration` and `Cooldown:SetCooldownFromDurationObject` accept such an object from an add-on. After that `GetValue`, `GetMinMaxValues`, `GetInterpolatedValue`, `GetCooldownTimes`, `GetCooldownDuration` and `GetCooldownDisplayDuration` give the add-on secret numbers (`SecretReturnsForAspect`), and `GetTimerDuration` gives the object.
- [x] Timing mutations, resets/defaults, assignment, and clock rebinding require an untainted caller when existing secret timing is involved. Failed authorization or argument validation leaves stored timing and clock unchanged. Forever host tests inspect each of the three timing slots separately across the setter/copy/assign/reset/defaults lifecycle and rejected mutations, so a partial-secret residue cannot satisfy an any-slot metadata check.

`/tmp/ellesmere-forever/secret-handoffs-tests-ledger.json` records 28/28 duration-core cases at the secret-handoff checkpoint; `/tmp/ellesmere-forever/secret-layout-tests-ledger.json` adds 3/3 duration-secret cases. The final 90-second trusted GUI acceptance also paints and removes the secret-duration aura. These prove the documented simulator policy on Forever only; plain duration behavior and other profiles retain their existing surface.

A text binding must keep the access boundary by itself. Numeric-slot write immutability and general VM secret arithmetic remain outside this slice.

### Rate and endpoint formulas

Source: clean-room answer 222. Builds: R = Retail 12.1.5.70688, P = PTR 12.1.7.70668, F = Forever 1.60.1.70707, M = Mists 5.5.4.70631. V = VERIFIED, I = INFERRED.

The object holds the duration `D >= 0`, the rate `r >= 0` and one endpoint: the start `s` (`SetTimeFromStart`, `SetTimeSpan`) or the end `e` (`SetTimeFromEnd`, `C_UnitAuras.GetAuraDuration`).

| Rule | R | P | F | M |
| --- | --- | --- | --- | --- |
| `SetTimeFromStart` stores `s`, `D`, `r` undivided | V | V engine setter, I Lua arguments | as P | as P |
| Omitted or nil rate is 1 | V | I | I | I |
| Rate 0 is stored, `GetModRate` returns 0, time calculations use 1 | V | I | I | I |
| `GetAuraDuration` builds from the end | V | V | V | V |
| Table formulas below | V | V | V | V |
| Getters take the modifier; default `RealTime` | V | I | I | I |
| Modifier values `RealTime=0`, `BaseTime=1` | V | I | I | I |
| Start of an end-set object stops at 0 | V | V | V | V: no limit |

- `RealTime` total is `D`. `BaseTime` total is `D / r` (`D` for `r == 0`).
- Start set: start `s`, end `s + total`.
- End set: start `e - total`, end `e`. On R, P and F a start below 0 is 0; the end stays `e` (answer 223, V).
- `remaining = 0` when `now >= end`, else `min(total, end - now)`. `elapsed = total - remaining`.
- Fractions are `elapsed / total` and `remaining / total`. For total 0, elapsed is 1 and remaining is 0 on R, P, F and M (V); Wrath, Era and Anniversary keep elapsed 0 (simulator choice).
- Example, `SetTimeFromStart(now, 20, 2)` read at `now + 5`: total 20 | 10, end `now + 20` | `now + 10`, remaining 15 | 5, elapsed 5 | 5, elapsed fraction 0.25 | 0.5 (`RealTime` | `BaseTime`).

`Cooldown:SetCooldownFromDurationObject` (answer 222 A3, VERIFIED on R, P, F and M):

- It reads a duration object natively, without its Lua getters, and takes the object's end: `s + D` for a set start, `e` for a set end. The start limit of the getters does not move that end.
- R, P, F: `duration = min(D, end)`, `start = end - duration`; a start of 0 with a duration that is not 0 becomes 1 ms, and the duration is 1 ms less. Example: end 10, duration 30 gives start 0.001, duration 9.999.
- M: start and total pass unchanged (end 10, duration 30 gives start -20, duration 30; the widget ends it at 10). The widget does nothing for a start of 0 with a duration.
- An unset object clears the cooldown.
- Wrath, Era and Anniversary follow M (simulator choice). A Lua table that only has the getter methods is read through them (simulator choice).

Not from answer 222 (simulator choices):

- Wrath, Era and Anniversary follow M for the start limit.
- Negative rates are rejected: simulator policy, native UNKNOWN.
- `SetTimeSpan(s,e)` stores `D = e - s`, `r = 1`. Times are not quantized to milliseconds.
- `IsZero` means `D == 0`. `HasStarted` (`now >= start`), `HasExpired` (`now >= end`) and `IsActive` use the span of their own modifier, default `RealTime` (answer 223: V on R, P, F and M). Zero durations report false for `HasStarted` and `IsActive`; `HasExpired` is true on Retail 12.0.5+ (from “fully elapsed”) and false on earlier profiles.
- Unknown modifiers and invalid bound clocks error. Clock rewind changes later observations without changing configured timing.

`Reset` produces `s=0,D=0,r=1` and retains the clock. `SetToDefaults` additionally selects the default simulator clock. Manual clocks now store finite time in host-owned userdata with only the five declared methods; lowercase `time` reads nil and is plain per-instance storage per clean-room answer (2026-12-17). `GetTime` returns one number; Set/Advance/Rewind/Reset return no values. Reset selects zero, not the optional initial timestamp. Fractional independent clock state and live duration reads are modeled. Cached declarations may postdate 12.0.7.

**INFERRED manual-clock policies:** retain the existing optional initial timestamp (omitted/nil means zero), permit signed finite timestamps and deltas, reject missing/nonnumeric/nonfinite mutation inputs and overflowing results before changing state, and return ordinary numeric clock state after authorized secret inputs. The cached factory has no declared input; its optional timestamp is a simulator extension, not historical/native evidence. Raw writes and Lua method replacement on manual-clock instances fail; userdata identity does not establish full native ScriptObject behavior.

Clock mutations, duration SetClock, and HasStarted/IsActive authenticate every supplied argument (including ignored extras) through `rilua::table_security::unwrap_secret` before any numeric, modifier, or receiver validation. Duration `SetClock` authenticates its clock input before receiver/timing validation and stores the decoded reference; HasStarted/IsActive authenticate their modifier before any validation and accept omitted/nil/RealTime/BaseTime. Invalid modifiers reject without changing state. Existing zero-span rules remain unchanged. Duration objects remain table proxies; generic bound clocks (including the timeline's userdata `time` protocol) retain existing support, so strict LuaDurationClock type identity is not claimed. Invalid/nonfinite generic bound clock time errors on clock-dependent queries.

These corrections remain shared with earlier simulator profiles because this provider is already ungated and Classic duration-clock behavior is exercised by `tests/classic_secret_policy.rs`. No earlier-client availability is inferred from the 12.0.7 page. New B06/B07 proof lives in the single `retail-12-0-7`-gated integration target `tests/patch_12_0_7_duration_clocks.rs`; the original eight groups cover clock representation, transitions, binding, and activity; a ninth covers authentication of ignored extras before validation. Execution results belong to the integration proof ledger.

## Common numeric formatting

Retail 12.0.5 source `data/third-party/warcraft-wiki/patch-api/sources/12.0.5-api-changes.txt:19` names AbbreviatedNumberFormatter, NumericRuleFormatter, and SecondsFormatter as duration Format consumers. Cached `NumericFormatterAPIDocumentation.lua` defines `FormatNumber(number) -> string` with `SecretArguments = "AllowedWhenUntainted"`; duration documentation declares all three Format methods with NumericFormatter arguments, RealTime default modifiers, and `SecretWhenNumericFormatterSecret`.

- [x] Accept real instances of all three formatter types in `FormatElapsedDuration`, `FormatRemainingDuration`, and `FormatTotalDuration`. Reuse each existing formatter's numeric contract, not an arbitrary Lua callback or a duck-typed table.
- [x] Apply the existing duration getter's omitted/nil, RealTime, or BaseTime modifier exactly once, returning one string. Reject unknown formatters and invalid modifiers without changing duration timing or formatter configuration.
- [x] Preserve secret duration, modifier, wrapped formatter, and formatter-derived output provenance. Retain existing untainted-caller requirements for decoded secret timing and arguments; do not clear caller or callback closure taint.
- [x] Keep derived secret time opaque at the SecondsFormatter Lua/curve boundary. Native abbreviated/numeric-rule dispatch and core duration queries must not deliver decoded time, modifiers, or formatter configuration to arbitrary Lua callbacks, including replaced getters, public FormatNumber methods, or string.format.

Conservative output propagation from secret duration/modifier/wrapped receiver is a **simulator guess**, not native-verified parity. Existing rendering bounds remain: abbreviated formatting models enUS/enGB; numeric rules retain their finite numeric printf policies; native SecondsFormatter uses the existing private localized backend, while profiles without that capability retain numeric-text output through a checked common FormatNumber entry. Adding duration consumption does not establish localized SecondsFormatter rendering on those profiles.

Future native probes: use all three real factories with a manual duration of base 2468/rate 2 at elapsed real time 300; compare total/elapsed/remaining outputs for omitted/nil, RealTime, and BaseTime. Repeat with secret timing, modifier, formatter references, and formatter-derived secrets in secure and tainted closures; record result secrecy, exact strings, callback input secrecy/closure taint, errors, and unchanged duration/configuration after rejection. Exact native coercions, error strings, secret-configuration policies, and callback evaluation ordering remain unverified.

## How it works

- [Lua API architecture](../lua-api.md)
- [Duration text binding](duration-text-binding.md)

## Implementation inventory

- `src/lua_api/globals/lua_duration_object.rs`: existing proxy factory, clock binding, method registration.
- `src/lua_api/globals/lua_duration_object/core.rs`: timing configuration, authenticated wrapped-slot storage, access checks, and queries.
- `duration_has_secret_values(&LuaState, Val) -> bool`: crate-private metadata helper for consumer handoffs; no payload exposure.

## Tests asserting this spec

- `tests/cooldown_widget.rs`: the Cooldown keeps the end of an end-set and a start-set object (A3).
- `tests/duration_core.rs`: answer 222 numbers, end-set objects and their start limit, rate 0, manual progression/rewind, rate modifiers, end/span configuration, reset, atomic validation, default time source, independent instances; percentage boundary/rewind, zero-span, invalid modifier, invalid clock, and seven Copy/Assign simulator-policy cases.
- `tests/duration_numeric_formatters.rs`: four default-profile cases cover all three actual formatter objects, concrete total/elapsed/remaining values, modifiers, secret provenance/caller guards, receiver/contract validation, captured numeric printf, trusted core getter dispatch despite Lua overrides, and unchanged state after errors. A fifth native-backend case covers opaque curve input and retained callback taint; it was feature-disabled in the earlier four-case proof; batch7 executes all five with PASS.
- Existing `tests/cooldown_widget.rs` and duration-text-binding tests: bounded consumer regression checks; these do not establish native core formulas.

Common formatting implementation `8f716ae99` / `789b6b91b` has focused default GREEN at parent build `9a50d8a5cc20d0adf0b7c529d237fc043ef57532`: all four `duration_numeric_formatters::` cases pass, including number-`__tostring` and overwritten-getter boundaries. Existing abbreviated formatter controls pass 4/4 and numeric-rule controls pass 7/7. Logs are `/tmp/patch-12.0.5-batch4-{duration-common-green,abbreviated-control,numeric-rule-control}.log`. Earlier build `a3ba2a23a` records 0/4 RED in `/tmp/patch-12.0.5-duration-common-red.log`: three incompatible abbreviated receivers and one decoded modifier sent to an overwritten Lua getter. The later number-`__tostring` assertions were not part of that RED binary. `/tmp/duration-numeric-formatters-proof.json` records the scope.

Batch5 compiled `e0a46d691` supersedes the prior primitive-text/raw-93 boundary: common format 5/5 including curve/closure taint, Seconds format 7/7 including cached garden consumer, configuration 7/7 and native-method controls 3/3 PASS. Exact argv/logs: `/tmp/patch-12.0.5-batch5-runs.json`; chronology: `/tmp/duration-numeric-formatters-proof.json`. These are bounded development GREEN for native-enabled simulator output, not native-client parity or final acceptance; independent verifier 76 and final Rust gates remain pending. Private bootstrap/registry integrity is trusted; no privileged debug/upvalue confidentiality claim.

`/tmp/verify-duration-percent-ledger.json` records the earlier seven-case percentage proof. The first Copy/Assign GREEN attempt at `19416ff84` did not compile: `/tmp/duration-copy-green-ledger.json` records E0308 before tests ran. `acb86ceda` corrects that mutability mismatch; `/tmp/duration-copy-green-retry-ledger.json` retains durable 7/7 output but lost its numeric exit code in a post-execution wrapper error. Final independent proof is `/tmp/verify-duration-copy-ledger.json`: all 15 `duration_core::` tests pass with exit 0 on 12.0.0, 12.0.5, 12.0.7, and Mists; format, default check, both default binaries, no-addons/no-saved-vars startup (`[]`), both affected validators, and all-manifest hash scanning pass. Historical warnings remain 6/6/1/6; default verification has none. This proves ordinary simulator policies only. Focused proof at `89a71308d`: `duration_core::` has three passing tests on PTR and retail; `test_patch_12_0_7_duration_objects_and_text_binding` passes on PTR. Bounded consumer run at `9aa4a1eb7` passed eight tests and failed one forbidden-object AuraContainer fixture; these are not a clean full consumer acceptance result.

## Cooldown zero-duration option

`SetCooldownFromDurationObject(duration, clearIfZero)` defaults `clearIfZero` to `true` in both pinned base and PTR declarations. The simulator interprets explicit `false` with a zero duration as preserving the cooldown's current start, duration, display duration, and rate. Omitted/true clears timing; nonzero duration objects update timing regardless of the flag. `tests/cooldown_widget.rs` covers these cases with real duration proxies and independent frames. This interpretation does not establish native, protected-call, or type semantics.

## Known gaps (current cycle)

- [ ] Native negative-rate, activity-predicate, reset, validation, and clock-binding semantics have no evidence.
- [ ] Mists, answer 223 (V): the native start of an end-set object wraps to unsigned 32-bit milliseconds when the end is less than the duration, and remaining and elapsed are then 0. The simulator keeps the negative start and a correct remaining time. Its clock starts at 0, so this case occurs here in normal use; it needs an end time less than one duration after clock zero.
- [ ] Text bindings test expiry with `RealTime`, so with `BaseTime` the text can show 0 before expiry, or expiry text while `BaseTime` remaining is above 0.
- [x] **INFERRED (Retail, R88h192; R88h207 pending):** `SetCooldownFromDurationObject` transfers timing from a genuine duration object with secret contents to the widget without invoking Lua getters or altering caller taint. The cooldown timing readout stays restricted, including when a secret zero preserves current timing. Ordinary Lua duration-proxy dispatch and the Forever secret caller guard do not change. The Retail declaration is `FrameAPICooldownDocumentation.lua:308–316`; its argument annotation does not describe access to fields inside a duration object.
- [ ] The PTR protected-function and forbidden-object boundaries remain unproven.
- [ ] Existing `test_patch_12_1_duration_binding_reference_lifetime_and_identity` expects a table from the separate duration-text-binding factory and fails with `type`; the core preserves its own table identity. Existing AuraContainer binding integration fails with `expected forbidden object reference`. These are separate consumer boundaries; this slice establishes no cause beyond their observed failures.

## Out of scope

- Curve evaluation is specified separately in [duration curve evaluation](duration-curve-evaluation.md); rendering remains outside this slice. Native copy/assignment identity, clock, coercion/error, custom-field, and lifecycle/GC semantics remain unverified.
- General secret-value propagation, native getter-return secrecy, protected/forbidden enforcement, and immutable proxy internals are not inferred from this bounded core policy.
- Consumer redesign or changes to duration-text-binding identity: preserve current proxy representation.

## Batch7 observed proof — 2026-10-01

Observed batch7 default build snapshot `c5ba89ae3d35a951cd77ca8b773b4bfc56ad9ebd`, rilua `6044544b960cd68b4b0c58bb3373412757c2caee`, compiled successfully in 34m51s. Exact argv, artifact SHA256 and referenced outputs: `/tmp/patch-12.0.5-batch7-integration-runs.json` and `/tmp/patch-12.0.5-batch7-lib-runs.json`. Independent verifier 104 report `/tmp/patch-12.0.5-batch7-independent-proof.md` was not yet available when recording these logs; no independently validated final acceptance, native parity or whole-page completion is claimed.

`duration_core::` PASS 27/27; common formatting PASS 5/5; Seconds format/configuration/native-method controls PASS 7/7/3 (`/tmp/patch-12.0.5-batch7-integration-3.log`, `/tmp/patch-12.0.5-batch7-integration-8.log`, `/tmp/patch-12.0.5-batch7-integration-9.log`, `/tmp/patch-12.0.5-batch7-integration-10.log`, `/tmp/patch-12.0.5-batch7-integration-11.log`). Native-method means simulator backend, not native client.
