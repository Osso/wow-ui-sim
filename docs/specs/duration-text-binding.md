# Duration text binding configuration

`C_DurationUtil.CreateDurationTextBinding` creates userdata handles backed by configuration in `src/c_api/duration_text_binding.rs`. The pinned `DurationTextBindingObjectAPIDocumentation.lua` declares `ObjectType = "Userdata"`. Documented `Assign` and `Copy` operations retain existing constructor, formatting, clock, and update scheduling behavior. See [the 12.0.7 API audit](../wiki/investigations/patch-12-0-7-api-audit.md) for existing compatibility limits.

## R17: Forever and Retail 12.1.5 contract

R17 compared Forever 1.60.1.70707 with Retail 12.1.5.70688. The measured decisions match. The full-lockdown XML state is modeled separately from ordinary forbidden state; its testable setter boundary is listed below. Exact binding clock, finalization, and all secret branches remain outside this measured contract.

- [ ] Fresh/default-reset bindings have no duration or FontString; `CanFormatText()` is false and `GetFormattedText()` returns `""`. A configured zero-duration text is returned while `CanFormatText()` stays false.
- [ ] `CanFormatText()` is true when duration is set and the format string is nonempty; it does not require a FontString or formatter. `SetFormatter` accepts a real NumericFormatter or its native copy, rejects tables and method-shaped user data before mutation, and resets the format to `"{}"` with that formatter.
- [ ] `SetDuration(nil)` and wrong duration types fail before state changes. `SetToDefaults()` clears duration, FontString, format, formatter, and fallback text. Self-assignment preserves values.
- [ ] `SetFontString` accepts either accessible FontString view; a tainted caller cannot pass a forbidden view. Wrong widget types and forged objects fail before replacing the previous value.
- [x] `SetFontString` rejects a fully locked-down FontString for secure and tainted callers, including public and forbidden views, with `Attempt to access fully locked-down object.`. The bounded five-API resolver contract, XML state and remaining UNKNOWN boundaries are in [ScriptObject full lockdown](script-object-full-lockdown.md).

## What it must do

- [ ] Expose the existing binding factory on Forever and Retail-family 12.0.7+. Keep color-curve methods limited to Forever and Retail-family 12.1+; earlier profiles do not gain a modeled binding factory. Rust profile selection controls availability without changing `GetBuildInfo`.

- [x] `Assign(other)` validates both binding objects before mutation, copies configuration into the receiver, and returns no values. Self-assignment preserves configuration and identity.
- [x] `Copy()` returns a distinct binding with independent configuration. Duration, font-string, clock, formatter, and color-curve object handles remain shared references.
- [x] Copy format-component containers and records while retaining formatter handles. Later source component mutations must not alter the assigned or copied binding.
- [x] Copy absent values as absent, clearing prior receiver configuration. Preserve enabled state, interval, modifier, expired/zero text, and color-curve property.
- [x] Support Blizzard `CustomAuraButton:SetDurationText(..., {binding=...})` without replacing the source binding's display target. Its `securecopy(options)` must copy ordinary option tables while retaining the binding handle; copied or forged tables are not binding objects.

### Best-effort representation policy

- [x] Binding handles are userdata: `rawget` and `rawset` reject them. Retained handles remain usable and preserve identity through explicit collection.
- [x] A copied binding retains its duration, clock, font-string, formatter, and color-curve references after caller references and the source binding are released. Mutating a shared resource remains observable through the retained copy.
- [ ] Binding methods are shared per class: every binding exposes the same function values, assigning to a method name (including `nil`) errors and never removes or replaces the method, and methods survive engine ticks. Non-method fields remain per-instance. (VERIFIED native on Retail 70688 and Forever 70707: full userdata with named metatable `DurationTextBinding`, methods shared through the metatable `__index` table, state in C++ fields; metatable `__newindex`/`__gc` contents remain UNKNOWN.)

The scalar host settings (`enabled`, `updateInterval`, `timeModifier`) stay captured per binding in a dedicated settings userdata created at binding creation; `Copy()` creates fresh settings for the copy and `Assign` copies scalar values through the receiver's own settings. `GetFormattedText` samples remaining time with the receiver's own settings (`sampleRemaining(settings, duration)`), never a shared or captured sibling.

These are simulator policies, not claims about native object layout or garbage collection. Configuration is independently owned by each binding; external resource handles remain shared. Existing assignment/copy tests cover configuration independence and receiver validation.

## Bounded secret-duration handoff — informed guesses

These are explicitly **simulator guesses**, not Forever-client probe results. The user cannot run Forever probes. Native aura code passes wrapped timing into duration objects and hands those objects to text bindings; the output/access policy below is chosen to avoid exposing plain timing to addon callbacks.

- A binding reports secret state when its input is a VM-owned secret wrapper or a duration with secret timing. Copy/Assign retain the same input handle and therefore its secrecy; defaults replace it with ordinary duration state.
- Formatting a secret input requires an untainted caller. Remaining-time reads and callback errors propagate; they are not replaced with `"0"` or prior/default text. Plain-input formatting keeps its existing behavior.
- The Forever/Retail 12.1.5 setter accepts authentic NumericFormatter objects (including NumericRuleFormatter copies), not arbitrary function/table/userdata callbacks (R17). Older-profile setter behavior remains separate.
- Native NumericRuleFormatter accepts only authenticated wrapped numbers through rilua's checked unwrap, then applies its existing finite validation and rounding model. Plain numbers retain their existing path. Returning a plain formatted result is permitted only after the secret argument's untainted authorization check; this is not a native-return-secrecy claim.
- R17 confirms duration-derived text carries the internal secret aspect. `UpdateFontString` preserves the existing [secret-origin widget readout boundary](aura-secret-display.md); exact live secret policies and every secrecy branch remain unverified.
- The secret branch captures bootstrap numeric/string conversion functions and private host wrap/unwrap callbacks. Later addon replacements must not receive plaintext timing through these conversions.

The existing formatter choice/clock/update model is not redesigned. General secret arithmetic, arbitrary userdata coercion, and native output-secrecy equivalence are not established. Native default SecondsFormatter behavior remains the existing bounded model, not newly claimed native formatting parity.

## Automatic engine updates — inferred timing policy

- Enabled bindings with a writable FontString update on the engine tick after frame OnUpdate handlers, so native aura assignment/configuration takes effect without explicit `UpdateFontString` calls.
- New bindings, configuration writes, Assign/Copy, defaults, and re-enabling request an update on the next tick. Otherwise `updateInterval` measures accumulated engine elapsed time since the previous automatic update. Disabled bindings do not update; missed intervals are not replayed in a burst.
- Duration-object clocks still determine the displayed remaining duration. The binding's existing default manual clock does not drive scheduler cadence. These timing choices are simulator policy, not native-probe results.
- Scheduling state is private and independent from copied configuration. The existing weak-key binding registry must not retain otherwise unreachable handles or their display targets.
- The engine invokes a privately retained bootstrap callback without clearing taint. Secret conversion captures, formatter callback taint, and secret-origin FontString read restrictions remain in force. A propagated binding-update error is sent to the existing Lua error handler; other bindings and later engine-tick/GC work still run. The failed update does not replace its label text. Existing plain-input function/table formatter error suppression is a pre-existing limitation, unchanged by this slice.

Development RED: `/tmp/forever-addon-audit/binding-tick-red-8ubmhouy/` records six failing automatic-update cases before scheduler implementation, including the real native CustomAuraButton initializer/assignment. At `748e36687`, those six targeted tests pass. A seventh error-isolation RED at `/tmp/forever-addon-audit/binding-tick-error-red-corrected-lk6be6q3/` shows a propagated formatter error aborting the tick. At `a61c6080d`, all seven targeted tests pass with unchanged source hashes: `/tmp/forever-addon-audit/binding-tick-isolated-green-v62gxa8x/{build-ledger.json,test-ledger.json}`. The intentional formatter-error case records its error while the healthy binding and frame metrics advance. Independent proof at `71d73ed81` reuses that exact source build and records fresh binding-copy 11/11, native formatter 7/7, numeric formatter 8/8, visibility error continuation 1/1, event error continuation 1/1, format, default check, PTR integration compilation, PTR binding-copy 7/7, and PTR native formatter 3/3: `/tmp/forever-addon-audit/verify-binding-tick-final-ledger.json`. The real ActionBarAuras replay at frozen `748e3668` observes `7s → 6s`, removal hiding the button, completion, zero Lua errors, and an unchanged host CVar hash: `/tmp/forever-addon-runtime/aba-duration-automatic-4rgzhxxk/ledger.json`.

## How it works

- [Numeric rule formatter](numeric-rule-formatter.md)
- [Aura option normalization](aura-container-options.md)

## Implementation inventory

- `src/c_api/duration_text_binding.rs` — binding factory, configuration copy model, weak scheduling metadata, and private engine callback.
- `src/lua_api/on_update.rs` — automatic binding updates after frame OnUpdate dispatch.
- `src/c_api/mod.rs` — module declaration.
- `src/lua_api/env_init/mod.rs` — initialization after existing bootstrap defaults and before secure-environment copying.

## Tests asserting this spec

- `tests/duration_text_binding_tick.rs` — automatic updates, native CustomAuraButton display, manual duration-clock progression, engine interval boundaries, disable/re-enable/configuration invalidation, independent copy/reset schedules, weak lifetime, secret conversion boundaries, and format-error isolation.

- `tests/duration_text_binding_copy.rs` — configuration/copy cases, R17 typed setters and empty state, both FontString views, XML full-lockdown rejection, and retained resources. Secret tests use authentic duration and formatter objects; arbitrary callback inputs are rejected.
- `tests/numeric_rule_formatter.rs::numeric_rule_formatter_secret_numbers_require_untainted_caller` — authenticated input, arbitrary userdata/wrapped-string rejection, and tainted-caller rejection.
- `src/loader/tests/wow_api_globals/startup_globals.rs::test_patch_12_1_duration_binding_reference_lifetime_and_identity` — retained identity and duration access; userdata expectation replaces the stale table expectation.
- `tests/numeric_rule_formatter.rs` — existing formatter-to-font-string binding behavior, including Forever.
- `src/c_api/duration_text_binding.rs::tests::duration_binding_availability_preserves_client_versions` — profile availability, modern-method boundary, and formatted FontString output.
- `tests/wowless_pass.rs::duration_binding_methods_survive_assignment_attempts_and_ticks` — shared method identity, non-removable methods, per-instance fields/state, and tick survival.
- Existing copy/configuration and native CustomAuraButton tests also run on Forever; unrelated native aura dependencies remain separate failures, not reasons to weaken these assertions.

## FontString object views (WM79)

WM79 verifies that `SetFontString` resolves the native FontString rather than requiring one cached Lua view. It infers that an untainted caller may use either view and that a tainted caller cannot use the forbidden view. The tainted-view error uses the native forbidden-object reason and `self:SetFontString(fontString)` usage suffix. Full restriction and secret-value behavior remains unknown.

## Known gaps (current cycle)

- [ ] Confirm the XML ScopedModifier full-lockdown flag and parent-at-creation inheritance are preserved as separate state, then prove unconditional SetFontString rejection and native error text. R18 identifies the native predicate; the simulator model is still pending.

The availability RED recorded a nil binding before formatting. PTR automatic scheduler runtime remains unproven because `duration_text_binding_tick.rs` is Forever-gated; PTR proof covers compilation, binding copy, and native formatter regression only. Native timing cadence, first-update behavior, expiry behavior, and output equivalence remain unverified. Existing plain function/table formatter error suppression remains unchanged. At `9476efcf5`, `secure-chain-tests-ledger.json` records the Forever native binding/copy group 7/7 and `c_api::duration_text_binding::tests::` 1/1 after profile availability sharing. This proves factory publication and existing binding behavior, not formatter threshold parity, broader GUI aura display, or new formatting/clock/color/scheduling semantics.

The representation-retention test passed on `client-retail` at `9a8189612` (one focused integration test). This proves the chosen handle/reference policy only; the existing copy/configuration tests were not rerun for this slice.

Focused proof at `92675f08d`: all six assignment/copy cases passed in `/tmp/pi-aura-followup-green.*`, including the actual `CustomAuraButton` initializer and secure-option copy. The earlier failed table-backed identity boundary is retained in `/tmp/pi-aura-three-models-green.*`; the source-backed userdata handle fixes it without accepting forgeable table markers.

Actual addon/SavedVariables startup returned `[]`, exit 0 after the separate dispel-filter, controlled-player token, and curve-userdata fixes (`/tmp/pi-accepted-final-startup.*`). This binding slice does not make broader native-fidelity claims.

## Out of scope

This retains existing best-effort formatting behavior. Native finalization, invalidation, metatable shape, ownership, and GC equivalence are not established; no finalizer or invalidation policy is added. Exact native clock/scheduling parity, expiration policy, color-curve evaluation, and general secret-value enforcement remain outside this proof. The bounded automatic engine scheduling and explicitly guessed secret-duration handoff above are included.
